//! `tools/bibliography.py --check` on small sample trees: each failure and the passing case.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Sample(PathBuf);

impl Sample {
    /// A sample tree that passes: `alpha` is complete, `beta` is an open gap.
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("bibliography_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let s = Self(dir);
        s.put("src/lib.rs", "pub mod m;\n");
        s.put("src/m.rs", "/// Alpha.\n///\n/// # How it fits\n/// Alone.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n");
        s.put("docs/bibliography/works.toml", "[w1]\nkind = \"book\"\nauthors = [\"A\"]\ntitle = \"T\"\nyear = \"unknown\"\nchecked = \"no\"\n");
        s.put("docs/bibliography/functions.toml", "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"see-also\" }]\nnote = \"n\"\n\n[\"beta\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"algorithm\" }]\nnote = \"n\"\n");
        s.put("docs/bibliography/first-gaps.txt", "beta\n");
        s.put("docs/missing-citations.txt", "beta\tno source read\n");
        s.put(
            "docs/methods/m.md",
            "## alpha\n\nText.\n\n## beta\n\nText.\n",
        );
        let (code, out) = s.run("--write");
        assert_eq!(code, 0, "{out}");
        s
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn edit(&self, rel: &str, from: &str, to: &str) {
        let path = self.0.join(rel);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(from), "{from:?} not in {rel}");
        fs::write(path, text.replace(from, to)).unwrap();
    }

    fn run(&self, mode: &str) -> (i32, String) {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
        let out = Command::new("python3")
            .arg("-I")
            .arg(tool)
            .arg(mode)
            .arg("--root")
            .arg(&self.0)
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.code().unwrap_or(-1), text)
    }

    fn fails_with(&self, needle: &str) {
        let (code, out) = self.run("--check");
        assert_eq!(code, 1, "{out}");
        assert!(out.contains(needle), "{needle:?} not in {out}");
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn good_sample_passes_and_write_is_stable() {
    let s = Sample::new("good");
    assert_eq!(s.run("--check").0, 0);
    let before = fs::read_to_string(s.0.join("src/m.rs")).unwrap();
    assert!(before.contains("# References"));
    s.run("--write");
    assert_eq!(before, fs::read_to_string(s.0.join("src/m.rs")).unwrap());
    assert_eq!(s.run("--check").0, 0);
}

#[test]
fn new_function_without_entry_fails_and_is_named() {
    let s = Sample::new("noentry");
    s.edit(
        "src/m.rs",
        "pub fn beta() {}",
        "pub fn beta() {}\npub fn gamma() {}",
    );
    s.fails_with("gamma: no entry");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let s = Sample::new("firstgaps");
    s.put("docs/bibliography/first-gaps.txt", "\n");
    s.fails_with("beta: not in docs/bibliography/first-gaps.txt");
}

#[test]
fn incomplete_function_must_be_in_gap_list() {
    let s = Sample::new("incomplete");
    s.put("docs/missing-citations.txt", "");
    s.fails_with("beta: not complete and not in docs/missing-citations.txt");
}

#[test]
fn complete_function_in_gap_list_fails() {
    let s = Sample::new("complete");
    s.edit("docs/missing-citations.txt", "beta\t", "alpha\tx\nbeta\t");
    s.edit("docs/bibliography/first-gaps.txt", "beta", "alpha\nbeta");
    s.fails_with("alpha: complete, but in docs/missing-citations.txt");
}

#[test]
fn name_missing_in_src_fails() {
    let s = Sample::new("nosrc");
    s.edit(
        "docs/bibliography/functions.toml",
        "[\"beta\"]",
        "[\"delta\"]",
    );
    s.fails_with("delta: not a public function in src/");
}

#[test]
fn ref_with_unknown_work_fails() {
    let s = Sample::new("nowork");
    s.edit(
        "docs/bibliography/functions.toml",
        "work = \"w1\", locator = \"missing\", read = \"none\", role = \"see-also\"",
        "work = \"zzz\", locator = \"missing\", read = \"none\", role = \"see-also\"",
    );
    s.fails_with("ref names no work: 'zzz'");
}

#[test]
fn via_without_via_key_fails() {
    let s = Sample::new("novia");
    s.edit(
        "docs/bibliography/functions.toml",
        "locator = \"missing\", read = \"none\", role = \"algorithm\"",
        "locator = \"p. 1\", read = \"via\", role = \"algorithm\"",
    );
    s.fails_with("read = via needs `via`");
}

#[test]
fn missing_heading_fails() {
    let s = Sample::new("noheading");
    s.put("docs/methods/m.md", "## alpha\n\nText.\n");
    s.fails_with("the heading of `method` is missing");
}

#[test]
fn direct_ref_without_locator_fails() {
    let s = Sample::new("noloc");
    s.edit(
        "docs/bibliography/functions.toml",
        "locator = \"missing\", read = \"none\", role = \"algorithm\"",
        "locator = \"missing\", read = \"direct\", role = \"algorithm\"",
    );
    s.fails_with("needs a locator");
}

#[test]
fn written_file_that_differs_fails() {
    let s = Sample::new("differs");
    s.put(
        "docs/pages/functions.md",
        "### alpha\n\n**Method:** m.\n\n**Sources:** old.\n",
    );
    s.fails_with("docs/pages/functions.md: differs from what --write gives");
}

#[test]
fn check_writes_the_made_files_and_does_not_compare_them() {
    let s = Sample::new("made");
    s.put("docs/pages/bibliography.md", "old\n");
    assert_eq!(s.run("--check").0, 0);
    let page = fs::read_to_string(s.0.join("docs/pages/bibliography.md")).unwrap();
    assert!(page.starts_with("# Bibliography"));
}

#[test]
fn spec_read_may_not_say_more_than_register() {
    let s = Sample::new("spec");
    s.put("spec/m.yaml", "citations:\n  - source: \"S\"\n    locator: \"p. 2\"\n    work: w1\n    read: direct\nvalidation:\n");
    s.fails_with("m.yaml: read: direct says more than the register for w1");
}
