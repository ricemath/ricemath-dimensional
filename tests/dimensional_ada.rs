//! Static checks of the Ada measured overloads: the page, the programs and
//! the gate step. The numeric Ada tests run in `ada/gate.sh`.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

#[test]
fn page_plain_example_first_then_measured_section() {
    let page = read("docs/ada.md");
    let plain = page.find("## Example").expect("plain example");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(plain < measured);
    let before = &page[..measured];
    assert!(!before.contains("Std_Dev"), "plain text has no uncertainty");
    let section = &page[measured..];
    for word in ["Note_Of", "Image", "near_limit", "Unavailable_Value"] {
        assert!(section.contains(word), "{word}");
    }
    assert!(section.contains("plain calls do not change"));
}

#[test]
fn measured_overloads_and_image_exist() {
    for unit in ["convection", "flow", "forces", "heat", "mass_transfer"] {
        let spec = read(&format!("ada/src/ricemath_dimensional-{unit}.ads"));
        assert!(spec.contains("Measured_Result"), "{unit}");
    }
    let conv = read("ada/src/ricemath_dimensional-convection.ads");
    assert!(conv.contains("function Image (N : Note) return String;"));
    assert!(conv.contains("Unavailable_Value : exception;"));
}

#[test]
fn ada_programs_are_built_and_run_by_the_gate() {
    let gpr = read("ada/tests/ricemath_dimensional_tests.gpr");
    let gate = read("ada/gate.sh");
    for main in ["measured_tests", "literal_calls"] {
        assert!(gpr.contains(&format!("{main}.adb")), "{main} in gpr");
        assert!(gate.contains(&format!("tests/{main}")), "{main} in gate");
    }
    let literal = read("ada/tests/literal_calls.adb");
    assert!(!literal.contains("Measured"), "literal calls only");
}

#[test]
fn reference_data_is_read_by_the_ada_tests() {
    let ada = read("ada/tests/measured_tests.adb");
    assert!(ada.contains("uncertain_reference.tsv"));
    assert_ne!(read("tests/data/uncertain_reference.tsv"), "");
    assert!(read("tests/features/dimensional_ada.feature").contains("Ada handles jumps"));
}

/// Functions that cannot have an Ada measured form, each with its reason.
/// Empty: every function with an uncertainty form in C has one in Ada.
const NO_ADA_FORM: [(&str, &str); 0] = [];

/// Names of the functions with a `_u` or `_propagate` form in the header.
/// The `_f32` form counts with its `f64` form.
fn header_uncertain_names(header: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_dimensional_") else {
            continue;
        };
        let base = rest
            .strip_suffix("_propagate")
            .or_else(|| rest.strip_suffix("_u"));
        if let Some(base) = base {
            let base = base.strip_suffix("_f32").unwrap_or(base);
            if !names.iter().any(|n| n == base) {
                names.push(base.to_string());
            }
        }
    }
    names
}

/// Lower-case names of the functions whose result is `Measured_Result`.
fn ada_measured_names(specs: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for unit in specs.split("function ").skip(1) {
        let name: String = unit
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let declaration = unit.split(';').next().unwrap_or("");
        let next = unit.split(" return ").nth(1).unwrap_or("");
        let measured =
            next.trim_start().starts_with("Measured_Result") && !declaration.contains("function");
        if measured {
            names.push(name.to_lowercase());
        }
    }
    names
}

fn all_specs() -> String {
    let mut all = String::new();
    let dir = format!("{}/ada/src", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("ada/src")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "ads"))
        .collect();
    files.sort();
    for file in files {
        all.push_str(&fs::read_to_string(file).expect("spec"));
        all.push('\n');
    }
    all
}

fn missing(header: &str, specs: &str) -> Vec<String> {
    let have = ada_measured_names(specs);
    header_uncertain_names(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !NO_ADA_FORM.iter().any(|(x, _)| x == n))
        .collect()
}

#[test]
fn every_c_uncertainty_form_has_an_ada_form() {
    let header = read("capi/include/ricemath_dimensional_uncertain.h");
    let names = header_uncertain_names(&header);
    assert!(names.len() >= 40, "header parsed: {}", names.len());
    let specs = all_specs();
    assert_eq!(missing(&header, &specs), Vec::<String>::new());
    for (name, reason) in NO_ADA_FORM {
        assert!(!reason.is_empty(), "{name} needs a reason");
    }
}

#[test]
fn coverage_test_fails_when_one_form_is_removed() {
    let header = read("capi/include/ricemath_dimensional_uncertain.h");
    let specs = all_specs();
    assert!(ada_measured_names(&specs).contains(&"froude".to_string()));
    let cut = specs.replace("function Froude", "function Froude_Gone");
    assert!(missing(&header, &cut).iter().any(|n| n == "froude"));
}

#[test]
fn page_lists_every_function_with_an_uncertainty_form() {
    let page = read("docs/ada.md").to_lowercase();
    let header = read("capi/include/ricemath_dimensional_uncertain.h");
    for name in header_uncertain_names(&header) {
        assert!(page.contains(&name), "{name} on docs/ada.md");
    }
}
