//! Generated C number forms must cover every indexed scalar function.
#[test]
fn indexed_forms_have_c_declarations() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_dimensional.h")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split("\t").collect();
        if cells[2] != "yes" { continue; }
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] != "-" {
                assert!(header.contains(&format!("rm_dimensional_{}_{}(", cells[1], suffix)), "missing {} {suffix}", cells[1]);
            }
        }
    }
}
