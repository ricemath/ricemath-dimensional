//! Executable README examples and checks that keep the public function index complete.

use core::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// Captures the printed output of a README example, so that a test can compare it.
macro_rules! println {
    ($($arg:tt)*) => {{
        let text = format!($($arg)*);
        OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(&text);
            out.push('\n');
        });
    }};
}

#[test]
fn readme_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::reynolds;
    let density = 2.0_f64; // test number, kg/m^3
    let speed = 3.0; // m/s
    let length = 4.0; // m
    let viscosity = 2.0; // Pa s
    let re = reynolds(density, speed, length, viscosity)?;
    println!("Reynolds number: {re}");
    Ok(())
}

#[test]
fn readme_block_2() {
    use ricemath_dimensional::reynolds;
    // The density is negative, so the function gives an error.
    match reynolds(-2.0_f64, 3.0, 4.0, 2.0) {
        Ok(re) => println!("Reynolds number: {re}"),
        Err(error) => println!("Error: {error}"),
    }
}

#[test]
fn readme_block_3() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::find;
    let number = find("Re")?;
    println!("{} is computed by {}", number.name, number.function);
    Ok(())
}

#[test]
fn readme_block_4() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::reynolds;
    let value = reynolds(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_5() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::reynolds_kinematic;
    let value = reynolds_kinematic(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_6() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::mach;
    let value = mach(2.0_f64, 3.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_7() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::froude;
    let value = froude(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_8() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::euler;
    let value = euler(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_9() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::strouhal;
    let value = strouhal(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_10() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::knudsen;
    let value = knudsen(2.0_f64, 3.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_11() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::weber;
    let value = weber(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_12() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::capillary;
    let value = capillary(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_13() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::bond;
    let value = bond(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_14() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::archimedes;
    let value = archimedes(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_15() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::galilei;
    let value = galilei(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_16() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::morton;
    let value = morton(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_17() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::ohnesorge;
    let value = ohnesorge(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_18() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::dean;
    let value = dean(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_19() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::rossby;
    let value = rossby(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_20() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::ekman;
    let value = ekman(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_21() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::cauchy;
    let value = cauchy(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_22() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::stokes_number;
    let value = stokes_number(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_23() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::forces::hartmann;
    let value = hartmann(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_24() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::schmidt;
    let value = schmidt(2.0_f64, 3.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_25() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::sherwood;
    let value = sherwood(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_26() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::lewis;
    let value = lewis(2.0_f64, 3.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_27() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::mass_peclet;
    let value = mass_peclet(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_28() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::mass::damkohler;
    let value = damkohler(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_29() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::mass::thiele_modulus;
    let value = thiele_modulus(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_30() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::mass::mass_stanton;
    let value = mass_stanton(2.0_f64, 3.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_31() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::mass::mass_biot;
    let value = mass_biot(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_32() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::prandtl;
    let value = prandtl(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_33() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::nusselt;
    let value = nusselt(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_34() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::biot;
    let value = biot(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_35() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::peclet;
    let value = peclet(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_36() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::stanton;
    let value = stanton(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_37() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::fourier;
    let value = fourier(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_38() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::heat::jakob;
    let value = jakob(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_39() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::heat::stefan;
    let value = stefan(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_40() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::heat::graetz;
    let value = graetz(2.0_f64, 3.0, 4.0, 5.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_41() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::heat::boiling;
    let value = boiling(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_42() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::grashof;
    let value = grashof(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_43() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::rayleigh;
    let value = rayleigh(2.0_f64, 3.0, 4.0, 5.0, 6.0, 7.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_44() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::richardson;
    let value = richardson(2.0_f64, 3.0, 4.0, 5.0, 6.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_45() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::eckert;
    let value = eckert(2.0_f64, 3.0, 4.0)?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_46() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, rank};
    let vars = [Dimension::AREA, Dimension::LENGTH];
    let r = rank(&vars)?;
    println!("rank = {r}");
    Ok(())
}

#[test]
fn readme_block_47() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, product_dimension};
    let vars = [
        Dimension::DENSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
        Dimension::DYNAMIC_VISCOSITY,
    ];
    let d = product_dimension(&vars, &[1, 1, 1, -1])?;
    println!("{:?}", d.exponents);
    Ok(())
}

#[test]
fn readme_block_48() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, MAX_VARIABLES, nullspace_basis};
    let vars = [
        Dimension::DENSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
        Dimension::DYNAMIC_VISCOSITY,
    ];
    let mut basis = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
    let count = nullspace_basis(&vars, &mut basis)?;
    println!("groups: {count}; powers: {:?}", &basis[0][..vars.len()]);
    Ok(())
}

#[test]
fn readme_block_49() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, MAX_VARIABLES, default_repeating};
    let vars = [
        Dimension::DENSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
        Dimension::DYNAMIC_VISCOSITY,
    ];
    let mut out = [0_usize; MAX_VARIABLES];
    let count = default_repeating(&vars, &mut out)?;
    println!("{:?}", &out[..count]);
    Ok(())
}

#[test]
#[rustfmt::skip] // The body must equal the narrow README block.
fn readme_block_50() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{
        Dimension, MAX_VARIABLES, pi::repeating_by_preference,
    };
    let vars = [
        Dimension::DENSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
        Dimension::DYNAMIC_VISCOSITY,
    ];
    let mut out = [0_usize; MAX_VARIABLES];
    let count = repeating_by_preference(&vars, &[3, 2, 1, 0], &mut out)?;
    println!("{:?}", &out[..count]);
    Ok(())
}

#[test]
fn readme_block_51() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, pi::is_repeating_set};
    let vars = [
        Dimension::DENSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
        Dimension::DYNAMIC_VISCOSITY,
    ];
    let good = is_repeating_set(&vars, &[0, 1, 2])?;
    println!("{good}");
    Ok(())
}

#[test]
#[rustfmt::skip] // The body must equal the narrow README block.
fn readme_block_52() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{
        Dimension, MAX_VARIABLES, Fraction, pi_groups,
    };
    let vars = [Dimension::AREA, Dimension::LENGTH];
    let mut groups = [[Fraction::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
    let count = pi_groups(&vars, &[1], &mut groups)?;
    println!("groups: {count}");
    for power in &groups[0][..vars.len()] {
        println!("power {}/{}", power.numer(), power.denom());
    }
    Ok(())
}

#[test]
fn readme_block_53() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Fraction, pi::pi_value};
    let group = [
        Fraction::ONE,
        Fraction::ONE,
        Fraction::ONE,
        Fraction::from_int(-1),
    ];
    let value = pi_value(&group, &[2.0_f64, 3.0, 4.0, 2.0])?;
    println!("{value}");
    Ok(())
}

#[test]
fn readme_block_54() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Fraction, pi::prototype_value};
    let group = [
        Fraction::ONE,
        Fraction::ONE,
        Fraction::ONE,
        Fraction::from_int(-1),
    ];
    let model = [2.0_f64, 3.0, 4.0, 2.0];
    let prototype = [2.0_f64, 1.0, 8.0, 2.0];
    let speed = prototype_value(&group, &model, &prototype, 1)?;
    println!("{speed}");
    Ok(())
}

#[test]
fn readme_block_55() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, format_dimension};
    let mut buffer = [0_u8; 64];
    let text = format_dimension(Dimension::PRESSURE, &mut buffer)?;
    println!("{text}");
    Ok(())
}

#[test]
fn readme_block_56() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::parse_dimension;
    let d = parse_dimension("M L^-1 T^-2")?;
    println!("{:?}", d.exponents);
    Ok(())
}

#[test]
fn readme_block_57() {
    use ricemath_dimensional::catalog;
    let all = catalog();
    println!("{} entries; the first is {}", all.len(), all[0].name);
}

#[test]
fn readme_block_58() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::find;
    let number = find("Re")?;
    println!("{} is computed by {}", number.name, number.function);
    Ok(())
}

/// Stops the test when an example gives an error.
fn must_pass(result: Result<(), ricemath_dimensional::Error>) {
    result.unwrap_or_else(|error| panic!("example failed: {error}"));
}

const README_BLOCKS: [fn(); 58] = [
    || must_pass(readme_block_1()),
    readme_block_2,
    || must_pass(readme_block_3()),
    || must_pass(readme_block_4()),
    || must_pass(readme_block_5()),
    || must_pass(readme_block_6()),
    || must_pass(readme_block_7()),
    || must_pass(readme_block_8()),
    || must_pass(readme_block_9()),
    || must_pass(readme_block_10()),
    || must_pass(readme_block_11()),
    || must_pass(readme_block_12()),
    || must_pass(readme_block_13()),
    || must_pass(readme_block_14()),
    || must_pass(readme_block_15()),
    || must_pass(readme_block_16()),
    || must_pass(readme_block_17()),
    || must_pass(readme_block_18()),
    || must_pass(readme_block_19()),
    || must_pass(readme_block_20()),
    || must_pass(readme_block_21()),
    || must_pass(readme_block_22()),
    || must_pass(readme_block_23()),
    || must_pass(readme_block_24()),
    || must_pass(readme_block_25()),
    || must_pass(readme_block_26()),
    || must_pass(readme_block_27()),
    || must_pass(readme_block_28()),
    || must_pass(readme_block_29()),
    || must_pass(readme_block_30()),
    || must_pass(readme_block_31()),
    || must_pass(readme_block_32()),
    || must_pass(readme_block_33()),
    || must_pass(readme_block_34()),
    || must_pass(readme_block_35()),
    || must_pass(readme_block_36()),
    || must_pass(readme_block_37()),
    || must_pass(readme_block_38()),
    || must_pass(readme_block_39()),
    || must_pass(readme_block_40()),
    || must_pass(readme_block_41()),
    || must_pass(readme_block_42()),
    || must_pass(readme_block_43()),
    || must_pass(readme_block_44()),
    || must_pass(readme_block_45()),
    || must_pass(readme_block_46()),
    || must_pass(readme_block_47()),
    || must_pass(readme_block_48()),
    || must_pass(readme_block_49()),
    || must_pass(readme_block_50()),
    || must_pass(readme_block_51()),
    || must_pass(readme_block_52()),
    || must_pass(readme_block_53()),
    || must_pass(readme_block_54()),
    || must_pass(readme_block_55()),
    || must_pass(readme_block_56()),
    readme_block_57,
    || must_pass(readme_block_58()),
];

/// Gives the body of each README Rust block, as the test copy of that block holds it.
fn readme_example_bodies() -> Vec<String> {
    let main = "fn main() -> Result<(), ricemath_dimensional::Error> {\n";
    include_str!("../README.md")
        .split("```rust\n")
        .skip(1)
        .map(|section| {
            let body = section.split("\n```").next().unwrap_or_default();
            match body.split_once(main) {
                Some((uses, rest)) => {
                    let inner = rest.trim_end().trim_end_matches('}').trim_end_matches('\n');
                    let inner = inner
                        .lines()
                        .map(|line| line.strip_prefix("    ").unwrap_or(line))
                        .collect::<Vec<_>>()
                        .join("\n");
                    format!("{}\n{inner}", uses.trim())
                }
                None => body.to_string(),
            }
        })
        .collect()
}

#[test]
fn readme_examples_match_executable_tests() {
    // Given a README Rust block, its body must equal the body of its executable test.
    let source = include_str!("doc_examples.rs");
    let bodies = readme_example_bodies();
    for (index, body) in bodies.iter().enumerate() {
        let wrapped = format!(
            "fn readme_block_{}() -> Result<(), ricemath_dimensional::Error> {{\n",
            index + 1
        );
        let plain = format!("fn readme_block_{}() {{\n", index + 1);
        let test = source
            .split(&wrapped)
            .nth(1)
            .or_else(|| source.split(&plain).nth(1))
            .unwrap_or_default();
        let test_body = test.split("\n}").next().unwrap_or_default();
        let normalized = test_body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        // A block that cannot fail has a test copy without the final `Ok(())`.
        let expected = if source.contains(&wrapped) {
            body.trim_end()
        } else {
            body.trim_end().trim_end_matches("Ok(())").trim_end()
        };
        assert_eq!(expected, normalized, "block {}", index + 1);
    }
    assert_eq!(bodies.len(), README_BLOCKS.len());
}

#[test]
fn readme_examples_print_the_block_after_them() {
    // Given each README Rust block, when it runs, then its printed output equals the text block after it.
    let readme = include_str!("../README.md");
    let sections: Vec<&str> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(sections.len(), README_BLOCKS.len());
    for (index, (section, block)) in sections.iter().zip(README_BLOCKS).enumerate() {
        let after = section.split_once("\n```\n\n```text\n");
        let expected = after
            .and_then(|(_, rest)| rest.split("```").next())
            .unwrap_or_else(|| panic!("block {} has no text block after it", index + 1));
        OUT.with(|out| out.borrow_mut().clear());
        block();
        let printed = OUT.with(|out| out.borrow().clone());
        assert_eq!(printed, expected, "block {}", index + 1);
    }
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, each free function must have exactly one index row with units.
    let readme = include_str!("../README.md");
    // Generated forms inherit the index entry of their plain function.
    let generated: Vec<String> = std::fs::read_dir("src/generated")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("pub fn ")?.split_once('('))
                .map(|(name, _)| name.to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    let mut count = 0;
    for declaration in include_str!("../src/lib.rs").split("\npub use ").skip(1) {
        let declaration = declaration.split(';').next().unwrap_or_default();
        let names = declaration.split_once('{').map_or_else(
            || declaration.rsplit("::").next().unwrap_or_default(),
            |(_, names)| names.trim_end_matches('}'),
        );
        for name in names.split(',').map(str::trim) {
            // Uncertainty forms are documented with their plain function, not indexed.
            if name.starts_with(char::is_lowercase)
                && !name.ends_with("_u")
                && !name.ends_with("_propagate")
                && !generated.iter().any(|form| form == name)
            {
                let prefix = format!("- [`{name}`](#{name}): ");
                assert_eq!(
                    readme
                        .lines()
                        .filter(|line| line.starts_with(&prefix))
                        .count(),
                    1,
                    "{name}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 33);
    assert!(readme.contains("dimensionless (unit 1)"));
    let mut remaining = readme;
    for heading in [
        "# ricemath-dimensional",
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        assert!(
            remaining.contains(heading),
            "missing or misplaced {heading}"
        );
        remaining = remaining.split_once(heading).map_or("", |(_, rest)| rest);
    }
}

#[test]
fn metadata_meets_search_limits() {
    // Given package and repository metadata, descriptions and search lists meet their limits.
    let package = include_str!("../Cargo.toml");
    let repository = include_str!("../docs/metadata.toml");
    for (text, limit) in [(package, 200), (repository, 350)] {
        let description = text
            .lines()
            .find_map(|line| line.strip_prefix("description = \""))
            .unwrap_or_default()
            .trim_end_matches('"');
        assert_ne!(description, "");
        assert!(description.chars().count() <= limit);
    }
    for (text, key, limit) in [(package, "keywords", 5), (repository, "topics", 20)] {
        let prefix = format!("{key} = [");
        let list = text
            .lines()
            .find_map(|line| line.strip_prefix(&prefix))
            .unwrap_or_default();
        let values = list
            .trim_end_matches(']')
            .split(',')
            .map(|item| item.trim().trim_matches('"'))
            .collect::<Vec<_>>();
        assert!(!values.is_empty() && values.len() <= limit);
        assert!(values.iter().all(|item| {
            !item.is_empty()
                && item
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        }));
    }
    assert!(package.contains("categories = [\"science\", \"mathematics\", \"no-std\"]"));
    let phrases = repository
        .split("search_phrases = [")
        .nth(1)
        .unwrap_or_default();
    assert!(
        (10..=20).contains(
            &phrases
                .lines()
                .filter(|line| line.trim().starts_with('"'))
                .count()
        )
    );
}

#[test]
fn all_readme_guides_match_executable_tests() {
    // Given README tasks, when read, then every guide has a matching executable example.
    let source = include_str!("doc_examples.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for link in include_str!("../README.md")
        .lines()
        .filter(|line| line.starts_with("- [") && line.contains("docs/guide/"))
    {
        let path = link
            .split("](")
            .nth(1)
            .unwrap_or_default()
            .trim_end_matches(").")
            .trim_start_matches("https://github.com/ricemath/ricemath-dimensional/blob/main/");
        let guide = std::fs::read_to_string(root.join(path)).expect("README guide must exist");
        assert!(guide.lines().count() <= 70, "{path}");
        for section in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Avoid pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(section), "{path}: {section}");
        }
        let name = path
            .trim_start_matches("docs/guide/")
            .trim_end_matches(".md")
            .replace('-', "_");
        let mut count = 0;
        for (index, block) in guide.split("```rust\n").skip(1).enumerate() {
            let body = block.split("```").next().unwrap_or_default();
            let signature = format!(
                "fn {name}_block_{}() -> Result<(), ricemath_dimensional::Error> {{\n",
                index + 1
            );
            let test = source
                .split(&signature)
                .nth(1)
                .expect("guide block must have a test");
            let normalized = test
                .split("\n}")
                .next()
                .unwrap_or_default()
                .lines()
                .map(|line| line.strip_prefix("    ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(body.trim_end(), normalized, "{path}");
            count += 1;
        }
        assert!(count > 0, "{path}");
    }
}

#[test]
fn buckingham_pi_groups_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, Fraction, MAX_VARIABLES, default_repeating, pi_groups};
    let vars = [Dimension::AREA, Dimension::LENGTH]; // m², m; dimensions only
    let mut repeating = [0; MAX_VARIABLES];
    let r = default_repeating(&vars, &mut repeating)?;
    let mut groups = [[Fraction::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
    let count = pi_groups(&vars, &repeating[..r], &mut groups)?;
    assert_eq!(count, 1);
    assert_eq!(groups[0][0], Fraction::new(-1, 2).unwrap());
    assert_eq!(groups[0][1], Fraction::ONE);
    println!("Repeating indices: {:?}", &repeating[..r]);
    println!(
        "Group exponents (area, length): {:?}",
        &groups[0][..vars.len()]
    );
    Ok(())
}

#[test]
fn dimension_matrix_rank_and_nullspace_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{
        Dimension, MAX_VARIABLES, nullspace_basis, product_dimension, rank,
    };
    let vars = [Dimension::AREA, Dimension::LENGTH]; // m², m; dimensions only
    let r = rank(&vars)?;
    let mut basis = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
    let count = nullspace_basis(&vars, &mut basis)?;
    assert_eq!(r, 1);
    assert_eq!(count, vars.len() - r);
    assert_eq!(&basis[0][..vars.len()], &[-1, 2]);
    let dimension = product_dimension(&vars, &basis[0][..vars.len()])?;
    assert_eq!(dimension, Dimension::DIMENSIONLESS);
    println!(
        "Rank: {r}; groups: {count}; powers: {:?}",
        &basis[0][..vars.len()]
    );
    Ok(())
}

#[test]
fn format_and_parse_dimensions_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, format_dimension, parse_dimension};
    let pressure = parse_dimension("M * L^-1 * T^-2")?;
    assert_eq!(pressure, Dimension::PRESSURE);
    let mut buffer = [0_u8; 64]; // UTF-8 bytes, not characters
    let text = format_dimension(pressure, &mut buffer)?;
    assert_eq!(text, "M L^-1 T^-2");
    println!("Pressure dimension: {text}");
    assert_eq!(parse_dimension(text)?, pressure);
    assert_eq!(parse_dimension("Theta")?, Dimension::TEMPERATURE);
    assert_eq!(parse_dimension("1")?, Dimension::DIMENSIONLESS);
    Ok(())
}

#[test]
fn reynolds_mach_and_flow_numbers_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{mach, reynolds, reynolds_kinematic};
    let density = 2.0_f64; // kg/m³
    let speed = 3.0; // m/s
    let length = 4.0; // m
    let viscosity = 2.0; // Pa s
    let sound_speed = 4.0; // m/s
    let re = reynolds(density, speed, length, viscosity)?;
    assert!((re - 12.0).abs() < 1e-12);
    assert_eq!(reynolds_kinematic(speed, length, viscosity / density)?, re);
    println!(
        "Re = {re}; Ma = {} (both unit 1)",
        mach(speed, sound_speed)?
    );
    Ok(())
}

#[test]
fn guide_index_covers_readme_tasks_and_local_links_resolve() {
    // Given README tasks, when indexed, then all pages and local link targets exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index =
        std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index must exist");
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    for line in readme
        .lines()
        .filter(|line| line.starts_with("- [") && line.contains("docs/guide/"))
    {
        let link = line
            .split("/blob/main/docs/guide/")
            .nth(1)
            .unwrap_or_default();
        let page = link.split(')').next().unwrap_or_default();
        assert!(index.contains(page), "index missing {page}");
    }
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guide directory") {
        let path = entry.expect("guide entry").path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for path in pages {
        let text = std::fs::read_to_string(&path).expect("Markdown page");
        let parent = path.parent().expect("page directory");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap_or_default();
            // The page for numbers with an uncertainty has the Languages line and footer of the user pages.
            if path.ends_with("numbers-with-an-uncertainty.md") && target.starts_with("https://") {
                continue;
            }
            let target = target
                .strip_prefix("https://github.com/ricemath/ricemath-dimensional/blob/main/")
                .unwrap_or(target);
            if path.ends_with("README.md") && target.contains("://") {
                continue;
            }
            assert!(!target.contains("://"), "external link: {target}");
            let file = target.split('#').next().unwrap_or_default();
            assert!(parent.join(file).exists(), "{}: {target}", path.display());
        }
    }
}

#[test]
fn heat_transfer_and_convection_numbers_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Error, biot, eckert, grashof, nusselt};
    let h = 3.0_f64; // W/(m² K), heat transfer coefficient
    let length = 2.0; // m
    let fluid_k = 4.0; // W/(m K)
    let solid_k = 8.0; // W/(m K)
    assert_eq!(nusselt(h, length, fluid_k)?.to_bits(), 1.5_f64.to_bits());
    assert_eq!(biot(h, length, solid_k)?.to_bits(), 0.75_f64.to_bits());
    // g (m/s²), beta (K^-1), dt (K), l (m), nu (m²/s)
    let gr = grashof(2.0_f64, 1.0, -4.0, 2.0, 4.0)?;
    assert_eq!(gr.to_bits(), (-4.0_f64).to_bits());
    let zero_dt = eckert(2.0_f64, 4.0, 0.0);
    assert!(matches!(zero_dt, Err(Error::InvalidInput { .. })));
    Ok(())
}

#[test]
fn mass_transfer_dimensionless_numbers_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Error, lewis, mass_peclet, schmidt, sherwood};
    let nu = 2.0_f64; // m²/s, kinematic viscosity
    let d = 4.0; // m²/s, mass diffusivity
    let alpha = 8.0; // m²/s, thermal diffusivity
    let hm = 3.0; // m/s, mass transfer coefficient
    let length = 2.0; // m
    assert_eq!(schmidt(nu, d)?.to_bits(), 0.5_f64.to_bits());
    assert_eq!(lewis(alpha, d)?.to_bits(), 2.0_f64.to_bits());
    assert_eq!(sherwood(hm, length, d)?.to_bits(), 1.5_f64.to_bits());
    assert_eq!(
        mass_peclet(0.0_f64, length, d)?.to_bits(),
        0.0_f64.to_bits()
    );
    assert!(matches!(
        schmidt(nu, 0.0),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    Ok(())
}

#[test]
fn lookup_dimensionless_number_definitions_block_1() -> Result<(), ricemath_dimensional::Error> {
    use ricemath_dimensional::{Dimension, Error, catalog, find};
    let re = find("Re")?;
    assert_eq!(re.name, "Reynolds number");
    assert_eq!(re.function, "reynolds");
    assert_eq!(re.definition, "rho v l / mu");
    assert_eq!(catalog().len(), 23);
    let froude = find("Fr")?;
    assert_eq!(froude.denominator, 2);
    let speed = froude.factors.iter().find(|factor| factor.name == "v");
    assert!(
        speed.is_some_and(|factor| factor.dimension == Dimension::SPEED && factor.exponent == 2)
    );
    assert!(matches!(
        find("re"),
        Err(Error::InvalidInput { name: "symbol", .. })
    ));
    Ok(())
}
