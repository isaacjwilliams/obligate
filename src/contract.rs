use std::error::Error;
use std::path::Path;

use crate::project::{Place, Problem, paths_in, read};

/// What `contract/` says, in the order it says it.
#[derive(Default)]
pub struct Contract {
    pub obligations: Vec<Obligation>,
    /// The paths in the `covers` blocks, from the top folder of the project.
    pub covered: Vec<String>,
    /// What is wrong with the Contract itself, whatever the tests are.
    pub problems: Vec<Problem>,
}

pub struct Obligation {
    /// Its part and number, such as `cart/C1`.
    pub id: String,
    pub place: Place,
}

impl Contract {
    /// Reads the `README.md` of each part. Without a `contract` folder, there are no obligations.
    pub fn read(root: &Path) -> Result<Self, Box<dyn Error>> {
        let mut contract = Self::default();
        for folder in paths_in(&root.join("contract"))? {
            let part = folder.file_name().unwrap_or_default().to_string_lossy();
            if folder.join("README.md").is_file() {
                contract.read_part(root, &part)?;
            }
        }
        if contract.obligations.is_empty() {
            let place = Place { file: "contract/<part>/README.md".into(), line: 1 };
            let message = "There are no obligations. Write the first one, such as `- **C1** A new cart is empty.`";
            contract.problems.push(Problem { place, message: message.into() });
        }
        Ok(contract)
    }

    fn read_part(&mut self, root: &Path, part: &str) -> Result<(), Box<dyn Error>> {
        let file = format!("contract/{part}/README.md");
        // The marks that started the code block the line is in, and the word after them.
        let mut block: Option<(String, String)> = None;
        for (index, line) in read(&root.join(&file))?.lines().map(str::trim_end).enumerate() {
            let place = Place { file: file.clone(), line: index + 1 };
            match &block {
                None => {
                    self.add_obligation(part, line, place);
                    block = block_started(line);
                }
                Some((marks, _)) if ends_block(line, marks) => block = None,
                Some((_, kind)) if kind == "covers" => self.add_covered_file(root, line.trim(), place),
                Some(_) => {}
            }
        }
        Ok(())
    }

    fn add_obligation(&mut self, part: &str, line: &str, place: Place) {
        let Some(number) = obligation_number(line) else { return };
        let id = format!("{part}/{number}");
        match self.obligations.iter().find(|obligation| obligation.id == id) {
            Some(first) => {
                let first = first.place.line;
                let message = format!("{id} is already used on line {first}. Use a number that was never used.");
                self.problems.push(Problem { place, message });
            }
            None => self.obligations.push(Obligation { id, place }),
        }
    }

    fn add_covered_file(&mut self, root: &Path, path: &str, place: Place) {
        if root.join(path).is_file() {
            self.covered.push(path.to_string());
        } else if !path.is_empty() {
            let message = format!("{path} isn't a file in this project. Correct the path, or remove the line.");
            self.problems.push(Problem { place, message });
        }
    }
}

/// Finds "```" and `covers` in "```covers". A block starts with at least three backticks or tildes.
fn block_started(line: &str) -> Option<(String, String)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|mark| ['`', '~'].contains(mark))?;
    let kind = line.trim_start_matches(mark);
    let marks = line.strip_suffix(kind)?;
    (marks.len() >= 3).then(|| (marks.to_string(), kind.trim().to_string()))
}

/// A block ends with the same marks that started it. More of them are fine too.
fn ends_block(line: &str, marks: &str) -> bool {
    let line = line.trim_start();
    line.starts_with(marks) && line.chars().all(|letter| marks.contains(letter))
}

/// Finds `C1` in `- **C1** A new cart is empty.`
fn obligation_number(line: &str) -> Option<&str> {
    let (number, _) = line.strip_prefix("- **")?.split_once("**")?;
    let digits = number.trim_start_matches(|letter: char| letter.is_ascii_uppercase());
    let is_number = !digits.is_empty() && digits.chars().all(|letter| letter.is_ascii_digit());
    (is_number && digits != number).then_some(number)
}
