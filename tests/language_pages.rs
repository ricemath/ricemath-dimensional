//! Repository checks for language pages and per-language function gaps.

#[path = "support/language_parity.rs"]
mod language_parity;

use std::fs;
use std::process::Command;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("readable page")
}

fn plain_words(text: &str, name: &str) -> Option<String> {
    let start = text.find(&format!("\n### {name}\n"))?;
    let rest = &text[start + 1..];
    let end = rest[4..].find("\n#").map_or(rest.len(), |i| i + 4);
    let at = rest[..end].find("**In plain words:**")?;
    let line = rest[at + "**In plain words:**".len()..end].lines().next()?;
    Some(line.trim().to_string())
}

fn base_names(shared: &str) -> Vec<String> {
    shared
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .filter(|n| !n.contains("::") && !n.ends_with("_u") && !n.ends_with("_propagate"))
        .map(str::to_string)
        .collect()
}

// Given a language page, when each function of the shared page is looked up, then it has a
// section with the same words, or its name is on the line "Not in this language".
#[test]
fn each_function_has_a_section_or_is_named_as_missing() {
    let shared = read("docs/pages/functions.md");
    for (page, alias) in [
        (
            "fortran/README.md",
            [("rank", "matrix_rank"), ("find", "find_number")].as_slice(),
        ),
        ("cobol/README.md", [].as_slice()),
    ] {
        let text = read(page);
        let missing: String = text
            .lines()
            .filter(|l| l.starts_with("Not in this language: "))
            .collect();
        let names = base_names(&shared);
        assert!(names.len() > 40, "the shared page lists the functions");
        for name in names {
            let local = alias
                .iter()
                .find(|a| a.0 == name)
                .map_or(name.as_str(), |a| a.1);
            let heading = format!("`{local}`");
            let own = plain_words(&text, &heading);
            if let Some(words) = own {
                assert_eq!(Some(words), plain_words(&shared, &name), "{page}: {name}");
            } else {
                assert!(
                    missing.contains(&format!("`{name}`")),
                    "{page}: no section for {name}"
                );
            }
        }
    }
}

// Given the pages, when tools/check_pages.py runs its self-test and its check, then both pass.
#[test]
fn page_check_passes_with_its_self_test() {
    for args in [
        ["-I", "tools/check_pages.py", "--self-test"],
        ["-I", "tools/check_pages.py", ""],
    ] {
        let mut command = Command::new("python3");
        command
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(&args[..if args[2].is_empty() { 2 } else { 3 }]);
        assert!(command.status().expect("python3").success(), "{args:?}");
    }
}
