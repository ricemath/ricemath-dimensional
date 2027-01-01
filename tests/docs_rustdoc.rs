//! Acceptance checks for approachable Rustdoc across the public API.

use std::collections::BTreeMap;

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
            owner = line
                .strip_prefix("impl ")
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap();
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
            .or_else(|| {
                (owner == "Float")
                    .then(|| text.strip_prefix("fn "))
                    .flatten()
            });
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
        // Uncertainty forms are documented in src/uncertain.rs and their own page sections.
        .filter(|(name, _)| {
            !name.ends_with("_u")
                && !name.ends_with("_propagate")
                && !name.starts_with("Measured::")
        })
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
        .filter(|path| !path.ends_with("uncertain.rs"))
        // Batch calls are macro-made wrappers described in docs/benchmarks.md, not page sections.
        .filter(|path| !path.ends_with("batch.rs"))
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
            let section = sections
                .get(name.as_str())
                .unwrap_or_else(|| panic!("{name}"));
            let opening = docs.split("\n\n").next().unwrap();
            assert_eq!(opening, field(section, "In plain words"), "{name}");
            assert!(opening.contains("Use "), "{name}: needs a use case");
            count += 1;
        }
    }
    // The fraction type is the shared one of the number crate: its methods are documented there,
    // and the page keeps their rows for the other languages.
    let shared = sections
        .keys()
        .filter(|n| n.starts_with("Rational::"))
        .count();
    assert_eq!(count + shared, sections.len());
}

#[test]
fn public_functions_connect_related_calls_and_reading() {
    // Given each function, when its relationship section is read, then links match the page.
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap();
    let sections = page_sections(&page);
    let targets: BTreeMap<_, _> = source_files()
        .into_iter()
        .flat_map(|path| {
            public_docs(&std::fs::read_to_string(&path).unwrap())
                .into_iter()
                .map(move |(name, _)| {
                    let target = if name.contains("::") {
                        format!("crate::{name}")
                    } else {
                        format!(
                            "crate::{}::{name}",
                            path.file_stem().unwrap().to_str().unwrap()
                        )
                    };
                    (name, target)
                })
        })
        .collect();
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
                assert!(
                    target.starts_with("Rational::")
                        || related.contains(targets.get(*target).unwrap()),
                    "{name}: {target}"
                );
                remaining = tail;
            }
            let detail = field(section, "More detail");
            let article = detail
                .split("https://en.wikipedia.org/wiki/")
                .nth(1)
                .unwrap();
            let slug = article.split([')', ' ', '\n']).next().unwrap();
            assert!(
                related.contains(&format!("https://en.wikipedia.org/wiki/{slug}")),
                "{name}"
            );
        }
    }
}

#[test]
fn documentation_scanner_recognizes_methods_traits_and_attributes() {
    // Given differently shaped items, when scanned, then only public function docs are collected.
    let source = "/// Ignore a type.\nstruct Item;\nimpl Item {\n/// Purpose.\n///\n/// Use it.\n#[must_use]\npub const fn value() -> u8 { 0 }\n}\n/// Private.\nfn hidden() {}\npub trait Float:\n{\n/// Convert.\n#[must_use]\nfn to_f64(self) -> f64;\n}\n";
    assert_eq!(
        public_docs(source),
        vec![
            ("Item::value".to_owned(), "Purpose.\n\nUse it.".to_owned()),
            ("Float::to_f64".to_owned(), "Convert.".to_owned()),
        ]
    );
}
