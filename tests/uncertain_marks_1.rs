//! The assigned pi functions have resolved uncertainty marks in the number-form lists.
#![cfg(test)]

use std::fs;
use std::path::Path;

const FUNCTIONS: [(&str, &str); 2] = [("pi", "pi_value"), ("pi", "prototype_value")];

#[test]
fn named_functions_have_resolved_uncertainty_marks() {
    // Given the assigned functions, when their lists are read, then each reason is resolved.
    let lists = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !lists.is_dir() {
        println!("number-form lists are absent in the unpacked package; skipping repository marks");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason_column = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|column| column == "reason")
            .unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
        let reason = row.split('\t').nth(reason_column).unwrap();
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: unresolved reason: {reason}"
        );
    }
}

#[test]
fn list_products_give_the_caller_monte_carlo_reason() {
    // Given list products, when no measured form is supplied, then the allowed reason explains why.
    let lists = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !lists.is_dir() {
        println!(
            "number-form lists are absent in the unpacked package; skipping repository reasons"
        );
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let row = text
            .lines()
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
        let reason = row.split('\t').nth(8).unwrap();
        assert!(
            reason
                .split("; ")
                .any(|part| part == "uncertain: list input, use Monte Carlo of the caller"),
            "{module}::{name}: missing list-input uncertainty reason: {reason}"
        );
    }
}
