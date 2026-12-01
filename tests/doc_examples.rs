//! Executable README examples and checks that keep the public function index complete.

#[test]
fn readme_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{find, reynolds};
    // Test numbers in SI units; these are not material property data.
    let density = 2.0_f64; // kg/m^3
    let speed = 3.0; // m/s
    let length = 4.0; // m
    let viscosity = 2.0; // Pa s
    let re = reynolds(density, speed, length, viscosity)?;
    assert!((re - 12.0).abs() < 1e-12);
    assert_eq!(find("Re")?.function, "reynolds");
    Ok(())
}

#[test]
fn readme_examples_match_executable_tests() {
    // Given a README Rust block, its body must equal the body of its executable test.
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for (index, section) in include_str!("../README.md").split("```rust\n").skip(1).enumerate() {
        let body = section.split("```").next().unwrap_or_default();
        let signature = format!("fn readme_block_{}() -> Result<(), ricemath_dimensional::Error> {{\n", index + 1);
        let test = source.split(&signature).nth(1).unwrap_or_default();
        let test_body = test.split("\n}").next().unwrap_or_default();
        let normalized = test_body.lines().map(|line| line.strip_prefix("    ").unwrap_or(line)).collect::<Vec<_>>().join("\n");
        assert_eq!(body.trim_end(), normalized);
        count += 1;
    }
    assert_eq!(count, 1);
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, each free function must have exactly one index row with units.
    let readme = include_str!("../README.md");
    let mut count = 0;
    for declaration in include_str!("../src/lib.rs").split("\npub use ").skip(1) {
        let declaration = declaration.split(';').next().unwrap_or_default();
        if let Some((_, names)) = declaration.split_once('{') {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.starts_with(char::is_lowercase) {
                    let prefix = format!("| `{name}` |");
                    assert_eq!(readme.lines().filter(|line| line.starts_with(&prefix)).count(), 1, "{name}");
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 33);
    assert!(readme.contains("Main inputs (SI units)"));
    assert!(readme.contains("dimensionless (unit 1)"));
}
