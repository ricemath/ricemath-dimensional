//! Acceptance checks for approachable Rustdoc across the public API.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

fn public_docs(source: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut docs = Vec::new();
    let mut owner = "";
    for line in source.split("#[cfg(test)]").next().unwrap().lines() {
        let text = line.trim();
        if let Some(text) = text.strip_prefix("///") {
            docs.push(text.trim().trim_start_matches("///").trim());
            continue;
        }
        if line.starts_with("impl ") {
            owner = line.strip_prefix("impl ").unwrap().split_whitespace().next().unwrap();
        } else if line.starts_with("pub trait Float:") {
            owner = "Float";
        } else if line == "}" {
            owner = "";
        }
        if text.starts_with("#[") {
            continue;
        }
        let signature = text
            .strip_prefix("pub const fn ")
            .or_else(|| text.strip_prefix("pub fn "))
            .or_else(|| (owner == "Float").then(|| text.strip_prefix("fn ")).flatten());
        if let Some(signature) = signature {
            let name = signature.split(['(', '<']).next().unwrap();
            let name = if owner.is_empty() {
                name.to_owned()
            } else {
                format!("{owner}::{name}")
            };
            result.push((name, docs.join("\n")));
        }
        docs.clear();
    }
    result
}

fn page_sections(page: &str) -> BTreeMap<&str, &str> {
    page.split("\n### ")
        .skip(1)
        .map(|section| section.split_once('\n').unwrap())
        .collect()
}

fn field<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(&format!("**{label}:**"))
        .unwrap()
        .1
        .trim()
        .split("\n\n")
        .next()
        .unwrap()
}

fn source_files() -> Vec<std::path::PathBuf> {
    std::fs::read_dir("src")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect()
}

#[test]
fn public_functions_open_with_the_page_purpose_and_use() {
    // Given each public function, when its opening is read, then purpose and use match the page.
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap();
    let sections = page_sections(&page);
    let mut count = 0;
    for path in source_files() {
        for (name, docs) in public_docs(&std::fs::read_to_string(path).unwrap()) {
            let section = sections.get(name.as_str()).unwrap_or_else(|| panic!("{name}"));
            let opening = docs.split("\n\n").next().unwrap();
            assert_eq!(opening, field(section, "In plain words"), "{name}");
            assert!(opening.contains("Use "), "{name}: needs a use case");
            count += 1;
        }
    }
    assert_eq!(count, sections.len());
}

#[test]
fn public_functions_connect_related_calls_and_reading() {
    // Given each function, when its relationship section is read, then links match the page.
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap();
    let sections = page_sections(&page);
    for path in source_files() {
        for (name, docs) in public_docs(&std::fs::read_to_string(path).unwrap()) {
            let related = docs
                .split_once("# How it fits\n")
                .unwrap_or_else(|| panic!("{name}: missing relationship section"))
                .1;
            let section = sections.get(name.as_str()).unwrap();
            let expected = field(section, "How it fits");
            // Page anchors become Rust links with fully qualified crate paths.
            let mut remaining = expected;
            while let Some((_, tail)) = remaining.split_once("](#") {
                let (anchor, tail) = tail.split_once(')').unwrap();
                let target = sections
                    .keys()
                    .find(|other| other.to_lowercase().replace(':', "") == anchor)
                    .unwrap();
                assert!(related.contains(&format!("crate::{target}")), "{name}: {target}");
                remaining = tail;
            }
            let detail = field(section, "More detail");
            let article = detail.split("https://en.wikipedia.org/wiki/").nth(1).unwrap();
            let slug = article.split([')', ' ', '\n']).next().unwrap();
            assert!(related.contains(&format!("https://en.wikipedia.org/wiki/{slug}")), "{name}");
        }
    }
}

fn without_docs(source: &str) -> Vec<&str> {
    source.lines().filter(|line| {
        let line = line.trim_start();
        !line.starts_with("///") && !line.starts_with("//!")
    }).collect()
}

#[test]
fn source_changes_preserve_code_and_existing_contracts() {
    // Given the task base, when source is compared, then code and all original doc facts remain.
    for path in source_files() {
        let original = Command::new("git")
            .args(["show", &format!("3b635f5afd843a41b69e11169bac08021fb328b4:{}", path.display())])
            .output()
            .unwrap();
        assert!(original.status.success());
        let original = String::from_utf8(original.stdout).unwrap();
        let current = std::fs::read_to_string(&path).unwrap();
        assert_eq!(without_docs(&original), without_docs(&current), "{}", path.display());
        let normalize = |text: &str| text.lines().filter_map(|line| {
            let line = line.trim_start();
            line.strip_prefix("///").or_else(|| line.strip_prefix("//!"))
                .map(|doc| doc.trim().trim_start_matches("///").trim().to_owned())
        }).filter(|line| !line.is_empty()).collect::<Vec<_>>();
        let old = normalize(&original);
        let new = normalize(&current);
        let mut remaining = new.as_slice();
        for line in old {
            let index = remaining.iter().position(|candidate| candidate == &line)
                .unwrap_or_else(|| panic!("{}: lost original documentation: {line}", path.display()));
            remaining = remaining.get(index + 1..).unwrap();
        }
    }
}

#[test]
fn documentation_scanner_recognizes_methods_traits_and_attributes() {
    // Given differently shaped items, when scanned, then only public function docs are collected.
    let source = "/// Ignore a type.\nstruct Item;\nimpl Item {\n/// Purpose.\n///\n/// Use it.\n#[must_use]\npub const fn value() -> u8 { 0 }\n}\n/// Private.\nfn hidden() {}\npub trait Float:\n{\n/// Convert.\n#[must_use]\nfn to_f64(self) -> f64;\n}\n";
    assert_eq!(public_docs(source), vec![
        ("Item::value".to_owned(), "Purpose.\n\nUse it.".to_owned()),
        ("Float::to_f64".to_owned(), "Convert.".to_owned()),
    ]);
    assert!(Path::new("docs/pages/functions.md").exists());
}
