use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::{Path, PathBuf};

use serde_json::Value;
use syn::{Attribute, Item, ItemFn, ItemMod, Meta};

use crate::project::{Place, Problem, files_in, read};

/// The tests and source files in a workspace.
///
/// They are found the way the compiler finds them: from the first file of each program, through every `mod`.
#[derive(Default)]
pub struct Code {
    root: PathBuf,
    /// Every Rust file that Cargo compiles.
    compiled: BTreeSet<PathBuf>,
    /// Every test that runs.
    pub tests: Vec<Test>,
    /// The files that the software is made from. Files that are only for tests are left out.
    pub sources: BTreeSet<String>,
    /// Comments that name an obligation, but aren't above a test that runs.
    pub problems: Vec<Problem>,
}

pub struct Test {
    /// Its program, and then its name as `cargo test` prints it, such as `outside::cart::it_is_empty`.
    pub name: String,
    pub place: Place,
    /// The obligations it names, such as `cart/C1`.
    pub proves: Vec<String>,
}

/// A `mod`, or a whole program.
struct Module {
    /// Its program and modules, such as `outside::cart`.
    name: String,
    /// Where the files for the modules inside it are.
    folder: PathBuf,
    is_source: bool,
    runs_tests: bool,
}

/// A Rust file that is being read.
struct File {
    name: String,
    lines: Vec<String>,
    /// The obligations named on each line. A test takes the ones above it, and what is left over is a problem.
    named: BTreeMap<usize, Vec<String>>,
}

impl Code {
    /// Reads every package in the workspace, as described by `cargo metadata`.
    pub fn read(root: &Path, workspace: &Value) -> Result<Self, Box<dyn Error>> {
        let mut code = Self { root: root.to_path_buf(), ..Self::default() };
        for package in list(&workspace["packages"]) {
            for program in list(&package["targets"]) {
                code.read_program(&program)?;
            }
            let settings = Path::new(text(&package["manifest_path"]));
            for folder in ["src", "tests"] {
                for path in files_in(&settings.with_file_name(folder))? {
                    code.read_forgotten_file(&path)?;
                }
            }
            // Web pages and other templates. By convention, a package keeps them in `templates/`.
            for path in files_in(&settings.with_file_name("templates"))? {
                code.sources.insert(code.name_of(&path));
            }
        }
        Ok(code)
    }

    /// Reads a library, an app or a file in `tests/`.
    fn read_program(&mut self, program: &Value) -> Result<(), Box<dyn Error>> {
        let path = Path::new(text(&program["src_path"]));
        let only_for_developers = ["test", "bench", "example"].contains(&text(&program["kind"][0]));
        let module = Module {
            name: text(&program["name"]).replace('-', "_"),
            folder: path.parent().unwrap_or(path).to_path_buf(),
            is_source: !only_for_developers,
            runs_tests: program["test"] == true,
        };
        self.read_file(path, &module)
    }

    fn read_file(&mut self, path: &Path, module: &Module) -> Result<(), Box<dyn Error>> {
        let text = read(path)?;
        let name = self.name_of(path);
        self.compiled.insert(path.to_path_buf());
        let code = syn::parse_file(&text).map_err(|error| format!("{name}:{}: {error}", error.span().start().line))?;
        if module.is_source {
            self.sources.insert(name.clone());
        }
        let lines: Vec<String> = text.lines().map(|line| line.trim_start().to_string()).collect();
        let mut file = File { name, named: obligations_named(&text), lines };
        self.read_items(&code.items, &mut file, module)?;
        for line in file.named.into_keys() {
            let place = Place { file: file.name.clone(), line };
            let message = "This comment isn't directly above a test that runs. Move it there, or remove it. An ignored \
                           test doesn't count.";
            self.problems.push(Problem { place, message: message.into() });
        }
        Ok(())
    }

    fn read_items(&mut self, items: &[Item], file: &mut File, module: &Module) -> Result<(), Box<dyn Error>> {
        for item in items {
            match item {
                Item::Mod(item) => self.read_module(item, file, module)?,
                Item::Fn(function) if module.runs_tests && is_test_that_runs(function) => {
                    self.tests.push(read_test(function, file, module));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn read_module(&mut self, item: &ItemMod, file: &mut File, parent: &Module) -> Result<(), Box<dyn Error>> {
        let name = item.ident.to_string();
        let module = Module {
            name: format!("{}::{name}", parent.name),
            folder: parent.folder.join(&name),
            is_source: parent.is_source && !item.attrs.iter().any(is_only_for_tests),
            runs_tests: parent.runs_tests,
        };
        if let Some((_, items)) = &item.content {
            return self.read_items(items, file, &module);
        }
        let files = [module.folder.with_extension("rs"), module.folder.join("mod.rs")];
        let Some(path) = files.iter().find(|path| path.is_file()) else {
            let line = item.ident.span().start().line;
            return Err(format!("{}:{line}: There's no file for `mod {name}`.", file.name).into());
        };
        self.read_file(path, &module)
    }

    /// Finds comments that name an obligation in Rust files that no `mod` includes, which Cargo never compiles.
    fn read_forgotten_file(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        if path.extension().is_some_and(|extension| extension == "rs") && !self.compiled.contains(path) {
            let message = "No `mod` includes this file, so its tests never run. Add one, or remove this comment.";
            for (line, _) in obligations_named(&read(path)?) {
                let place = Place { file: self.name_of(path), line };
                self.problems.push(Problem { place, message: message.into() });
            }
        }
        Ok(())
    }

    /// A file's path from the top folder of the project.
    fn name_of(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).unwrap_or(path).display().to_string()
    }
}

/// Takes the obligations named in the comments and attributes directly above a test.
fn read_test(function: &ItemFn, file: &mut File, module: &Module) -> Test {
    let line = function.sig.fn_token.span.start().line;
    let first = function.attrs.first().map_or(line, |attribute| attribute.pound_token.span.start().line);
    let comments = file.lines[..first - 1].iter().rev().take_while(|line| line.starts_with("//")).count();
    let proves = ((first - comments)..line).filter_map(|line| file.named.remove(&line)).flatten().collect();
    let name = format!("{}::{}", module.name, function.sig.ident);
    Test { name, place: Place { file: file.name.clone(), line }, proves }
}

/// Finds the comments such as `// Contract: cart/C1, cart/C2`: the number of each line, and the obligations it names.
fn obligations_named(code: &str) -> BTreeMap<usize, Vec<String>> {
    let mut named = BTreeMap::new();
    for (index, line) in code.lines().enumerate() {
        if let Some(ids) = line.trim_start().strip_prefix("// Contract:") {
            let ids = ids.split(',').map(|id| id.trim().to_string()).filter(|id| !id.is_empty());
            named.insert(index + 1, ids.collect());
        }
    }
    named
}

/// True for `#[test]`, and for others that end in `test`, such as `#[tokio::test]`.
fn is_test_that_runs(function: &ItemFn) -> bool {
    let is_test = |attribute: &Attribute| attribute.path().segments.last().is_some_and(|name| name.ident == "test");
    let is_ignored = |attribute: &Attribute| attribute.path().is_ident("ignore");
    function.attrs.iter().any(is_test) && !function.attrs.iter().any(is_ignored)
}

/// True for `#[cfg(test)]`.
fn is_only_for_tests(attribute: &Attribute) -> bool {
    matches!(&attribute.meta, Meta::List(list) if list.path.is_ident("cfg") && list.tokens.to_string() == "test")
}

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
