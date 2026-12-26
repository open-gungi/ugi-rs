//! Section 3.1 of `client.md`.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::stage::{Stage, spec};

#[test]
fn scenarios() {
    let file = spec("client/scenarios.json");
    let scenarios = file["scenarios"].as_array().unwrap();
    assert!(!scenarios.is_empty());
    let mut failed = Vec::new();
    for scenario in scenarios {
        println!("{}: {}", scenario["id"], scenario["about"]);
        let play = || Stage::new().play(&scenario["steps"]);
        if catch_unwind(AssertUnwindSafe(play)).is_err() {
            failed.push(&scenario["id"]);
        }
    }
    println!("{} scenarios played", scenarios.len());
    assert!(failed.is_empty(), "failed: {failed:?}");
}
