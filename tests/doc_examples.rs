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
    for (index, section) in include_str!("../README.md")
        .split("```rust\n")
        .skip(1)
        .enumerate()
    {
        let body = section.split("```").next().unwrap_or_default();
        let signature = format!(
            "fn readme_block_{}() -> Result<(), ricemath_dimensional::Error> {{\n",
            index + 1
        );
        let test = source.split(&signature).nth(1).unwrap_or_default();
        let test_body = test.split("\n}").next().unwrap_or_default();
        let normalized = test_body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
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
        let names = declaration.split_once('{').map_or_else(
            || declaration.rsplit("::").next().unwrap_or_default(),
            |(_, names)| names.trim_end_matches('}'),
        );
        for name in names.split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                let prefix = format!("| `{name}` |");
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
    assert!(readme.contains("Main inputs (SI units)"));
    assert!(readme.contains("dimensionless (unit 1)"));
    let mut remaining = readme;
    for heading in [
        "# ricemath-dimensional",
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Find a function by quantity",
        "## Handle errors and choose inputs",
        "## Check accuracy and validation coverage",
        "## Other languages",
        "## Citations and licence",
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
            .trim_end_matches(").");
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
    use ricemath_dimensional::{Dimension, MAX_VARIABLES, Rational, default_repeating, pi_groups};
    let vars = [Dimension::AREA, Dimension::LENGTH]; // m², m; dimensions only
    let mut repeating = [0; MAX_VARIABLES];
    let r = default_repeating(&vars, &mut repeating)?;
    let mut groups = [[Rational::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
    let count = pi_groups(&vars, &repeating[..r], &mut groups)?;
    assert_eq!(count, 1);
    assert_eq!(groups[0][0], Rational::new(-1, 2)?);
    assert_eq!(groups[0][1], Rational::ONE);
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
        let link = line.split("](docs/guide/").nth(1).unwrap_or_default();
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
