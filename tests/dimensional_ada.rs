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
    assert!(!read("tests/data/uncertain_reference.tsv").is_empty());
    assert!(read("tests/features/dimensional_ada.feature").contains("Ada handles jumps"));
}
