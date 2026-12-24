//! Given the Python and R user pages, a plain call comes first and the measured calls come later.

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn before_measured(page: &str, marker: &str) -> String {
    let at = page.find(marker).unwrap();
    page[..at].to_string()
}

#[test]
fn python_page_opens_with_a_plain_call() {
    // Given the Python page, when the text before "## Functions" is read, then it has a plain call and no deviation term.
    let page = read("python/README.md");
    let head = before_measured(&page, "## Functions").to_lowercase();
    assert!(head.contains("dim.reynolds(2.0, 3.0, 4.0, 2.0)"));
    assert!(!head.contains("std_dev") && !head.contains("uncertain") && !head.contains("measured"));
}

#[test]
fn python_page_shows_both_calls_and_the_unchanged_sentence() {
    // Given the Python page, when the measured section is read, then it shows a plain and a measured call and the sentence.
    let page = read("python/README.md");
    let section = page.split("## Uncertain inputs").nth(1).unwrap();
    let section = section.split("\n## ").next().unwrap();
    assert!(section.contains("plain = dim.reynolds(2.0, 3.0, 4.0, 2.0)"));
    assert!(section.contains("measured = dim.reynolds(2.0, speed, 4.0, 2.0)"));
    assert!(section.contains("Plain calls do not change"));
    assert!(read("docs/python.md").contains("Plain calls do not change"));
}

#[test]
fn r_page_opens_with_a_plain_call_and_shows_both_later() {
    // Given the R page, when read in order, then the plain example precedes the measured section that holds both calls.
    let page = read("r/README.md");
    let plain_at = page
        .find("print(reynolds(998.2, 1.5, 0.05, 0.001002))")
        .unwrap();
    let section_at = page.find("## Uncertain inputs").unwrap();
    assert!(plain_at < section_at);
    let head = page[..section_at].to_lowercase();
    assert!(!head.contains("std_dev") && !head.contains("uncertain"));
    let section = &page[section_at..];
    assert!(section.contains("plain <- reynolds(998.2, 1.5, 0.05, 0.001002)"));
    assert!(section.contains("measured <- reynolds(998.2, speed, 0.05, 0.001002)"));
    assert!(section.contains("Plain calls do not change"));
}
