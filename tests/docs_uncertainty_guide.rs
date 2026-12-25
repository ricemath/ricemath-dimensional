//! Checks the guide page for numbers with an uncertainty: order, executable example, links and the function reference.

use ricemath_dimensional::uncertain::Measured;
use ricemath_dimensional::{reynolds, reynolds_u};

const GUIDE_PATH: &str = "docs/guide/numbers-with-an-uncertainty.md";

fn read(path: &str) -> String {
    std::fs::read_to_string(path).expect("page")
}

fn guide_block(page: &str, fence: &str) -> String {
    let start = page.find(fence).expect("block") + fence.len();
    page[start..].split("```").next().expect("end").to_string()
}

#[test]
fn guide_example_output_equals_the_program_output() {
    // Given the Rust example on the guide, when its calls run, then they print the text block of the page.
    let plain = reynolds(998.2_f64, 1.5, 0.05, 0.001002).expect("plain");
    let speed = Measured::new(1.5, 0.03).expect("speed");
    let measured = reynolds_u(
        Measured::exact(998.2_f64),
        speed,
        Measured::exact(0.05),
        Measured::exact(0.001002),
    )
    .expect("measured");
    assert_eq!(measured.value.to_bits(), plain.to_bits());
    let printed = format!(
        "plain: {plain}\nvalue: {}\nstd_dev: {}\n",
        measured.value, measured.std_dev
    );
    let page = read(GUIDE_PATH);
    assert_eq!(guide_block(&page, "```text\n"), printed);
    let code = guide_block(&page, "```rust\n");
    for line in [
        "let plain = reynolds(998.2_f64, 1.5, 0.05, 0.001002)?;",
        "let speed = Measured::new(1.5, 0.03)?;",
        "Measured::exact(998.2_f64),",
        "Measured::exact(0.05),",
        "Measured::exact(0.001002),",
    ] {
        assert!(code.contains(line), "{line}");
    }
}

#[test]
fn guide_second_section_says_nothing_changes() {
    // Given the guide, when its headings are read, then the second one says that nothing changes without uncertainty.
    let page = read(GUIDE_PATH);
    let headings: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headings[1], "## Without uncertainty nothing changes");
    let section = page
        .split("## Without uncertainty nothing changes")
        .nth(1)
        .expect("section")
        .split("\n## ")
        .next()
        .expect("body");
    assert!(section.contains("no new argument"));
    assert!(section.contains("same") || section.contains("keeps"));
    let plain = page.find("reynolds(998.2_f64").expect("plain call");
    let measured = page.find("reynolds_u(").expect("measured call");
    assert!(plain < measured);
    for word in ["near_limit", "unavailable", "Correlated", "first order"] {
        assert!(page.contains(word), "{word}");
    }
}

#[test]
fn readme_shows_the_plain_call_before_the_uncertain_section() {
    // Given README.md, when read, then the plain Quick start comes first and the later section links to the guide.
    let readme = read("README.md");
    let quick = readme.find("## Quick start").expect("quick start");
    let later = readme
        .find("## Numbers with an uncertainty")
        .expect("section");
    assert!(quick < later);
    assert!(!readme[..later].to_lowercase().contains("std_dev"));
    assert!(!readme[..later].to_lowercase().contains("uncertain"));
    let section = readme[later..].split("\n## ").next().expect("section");
    assert!((5..=10).contains(&section.lines().filter(|l| !l.is_empty()).count()));
    assert!(section.contains("numbers-with-an-uncertainty.md"));
    assert!(section.contains("Plain calls do not change"));
}

#[test]
fn pages_link_the_guide_and_the_page_check_covers_it() {
    // Given the language pages and the page check, when read, then each links the guide and the check lists it.
    let name = "numbers-with-an-uncertainty.md";
    assert!(read("docs/guide/index.md").contains(name));
    for path in [
        "python/README.md",
        "java/README.md",
        "r/README.md",
        "wasm/js/README.md",
        "docs/perl.md",
        "docs/matlab.md",
        "docs/excel.md",
        "docs/pages/functions.md",
    ] {
        assert!(read(path).contains(name), "{path}");
    }
    let check = read("tools/check_pages.py");
    assert!(check.contains(name) && check.contains("docs/guide"));
    assert!(read(GUIDE_PATH).contains("<!-- user-page -->"));
}

#[test]
fn functions_page_names_the_uncertain_form_of_each_function_in_scope() {
    // Given the scope table, when functions.md is read, then each in-scope function has its uncertain form, and the others say plain numbers only.
    let scope = read("docs/uncertainty-scope.md");
    let page = read("docs/pages/functions.md");
    let mut count = 0;
    for row in scope.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let name = cells[1]
            .trim_matches('`')
            .rsplit("::")
            .next()
            .expect("name");
        let found = page
            .split(&format!("\n### {name}\n"))
            .nth(1)
            .map(|body| body.split("\n#").next().unwrap_or_default());
        let in_scope = cells[2].starts_with("in");
        assert!(found.is_some() || !in_scope, "section {name}");
        let section = found.unwrap_or_default();
        if in_scope {
            count += 1;
            assert!(section.contains(&format!("`{name}_u`")), "{name}");
            assert!(section.contains("near_limit"), "{name}");
            assert!(
                section.contains("jump") || section.contains("Corners and jumps"),
                "{name}"
            );
        } else if found.is_some() {
            assert!(section.contains("takes plain numbers only"), "{name}");
        }
    }
    assert_eq!(count, 42);
}
