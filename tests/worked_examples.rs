//! Checks the printed results on the worked examples page.

use ricemath_dimensional::{Dimension, MAX_VARIABLES, nullspace_basis, prandtl, rank, reynolds};

#[test]
fn worked_examples_match_the_printed_results() -> Result<(), ricemath_dimensional::Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        eprintln!("worked examples skipped: docs/pages is absent in this package");
        return Ok(());
    }
    let page = std::fs::read_to_string(folder.join("examples.md"))
        .expect("worked examples page must be present");
    let expected = [
        format!(
            "Re = {:.0} (unit 1)\n",
            reynolds(1000.0_f64, 2.0, 0.05, 0.001)?
        ),
        format!("Pr = {:.1} (unit 1)\n", prandtl(4.0_f64, 2.0, 8.0)?),
        {
            let variables = [Dimension::LENGTH, Dimension::TIME, Dimension::SPEED];
            let mut groups = [[0_i64; MAX_VARIABLES]; 1];
            let count = nullspace_basis(&variables, &mut groups)?;
            assert_eq!(count, 1);
            format!(
                "rank = {}; powers = {:?}\n",
                rank(&variables)?,
                &groups[0][..variables.len()]
            )
        },
    ];
    let rust_inputs = [
        "reynolds(1000.0_f64, 2.0, 0.05, 0.001)",
        "prandtl(4.0_f64, 2.0, 8.0)",
        "[Dimension::LENGTH, Dimension::TIME, Dimension::SPEED]",
    ];
    let python_inputs = [
        "dim.reynolds(1000.0, 2.0, 0.05, 0.001)",
        "dim.prandtl(4.0, 2.0, 8.0)",
        "dim.nullspace_basis(variables, 1)[0]",
    ];
    let sections: Vec<_> = page.split("\n## ").skip(1).collect();
    assert!(
        sections.len() >= 3,
        "page must have at least three examples"
    );
    for (index, section) in sections.iter().take(3).enumerate() {
        assert!(
            section.contains("```rust\n"),
            "example {} has no Rust block",
            index + 1
        );
        assert!(
            section.contains("```python\n"),
            "example {} has no Python block",
            index + 1
        );
        assert!(
            section.contains(rust_inputs[index]),
            "example {} Rust inputs differ from the checked calculation",
            index + 1
        );
        assert!(
            section.contains(python_inputs[index]),
            "example {} Python inputs differ from the checked calculation",
            index + 1
        );
        let output = section
            .split_once("```text\n")
            .and_then(|(_, rest)| rest.split_once("```").map(|(text, _)| text))
            .expect("example must have a printed result");
        assert_eq!(
            output,
            expected[index],
            "example {} printed result",
            index + 1
        );
    }
    Ok(())
}
