//! Runs obligate on itself, the way any project does.

// Contract: check/K1, check/K2, check/K3
#[test]
fn the_contract_is_met() {
    obligate::check();
}
