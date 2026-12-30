//! Pin plain calls. Regenerate deliberately with:
//! `cargo test --offline --locked -j 2 --test plain_api_unchanged dump_plain_snapshot -- --nocapture | python3 -I tools/oracle/gen_plain_api.py`
//! Tests only read the baseline; the generator owns writing it.

use std::collections::BTreeMap;
use std::fs;

fn signatures() -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    for entry in fs::read_dir("src").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_str().unwrap();
        let source = fs::read_to_string(&path).unwrap();
        let mut owner = String::new();
        let mut pending = String::new();
        for line in source.split("#[cfg(test)]").next().unwrap().lines() {
            let clean = line.trim();
            if clean.starts_with("//") || clean.starts_with("pub fn $") {
                continue;
            }
            if let Some(name) = clean
                .strip_prefix("impl ")
                .and_then(|s| s.strip_suffix(" {"))
            {
                owner = name.to_owned();
            } else if clean.starts_with("pub trait Float") {
                owner = "Float".to_owned();
            } else if line == "}" {
                owner.clear();
            }
            if clean.starts_with("pub fn ")
                || clean.starts_with("pub const fn ")
                || (owner == "Float" && clean.starts_with("fn "))
            {
                pending = clean.to_owned();
            } else if !pending.is_empty() {
                pending.push(' ');
                pending.push_str(clean);
            }
            if !pending.is_empty() && (pending.contains('{') || pending.ends_with(';')) {
                let signature = pending
                    .split('{')
                    .next()
                    .unwrap()
                    .trim()
                    .trim_end_matches(';');
                let name = signature
                    .split("fn ")
                    .nth(1)
                    .unwrap()
                    .split(['<', '('])
                    .next()
                    .unwrap();
                let key = if owner.is_empty() {
                    format!("{module}::{name}")
                } else {
                    format!("{module}::{owner}::{name}")
                };
                result.insert(
                    format!("rust {key}"),
                    signature.split_whitespace().collect::<Vec<_>>().join(" "),
                );
                pending.clear();
            }
        }
    }
    for line in fs::read_to_string("capi/include/ricemath_dimensional.h")
        .unwrap()
        .lines()
    {
        if line.contains("rm_dimensional_") && line.ends_with(");") {
            let before = line.split('(').next().unwrap();
            let name = before
                .split_whitespace()
                .last()
                .unwrap()
                .trim_start_matches('*');
            result.insert(
                format!("c {name}"),
                line.split_whitespace().collect::<Vec<_>>().join(" "),
            );
        }
    }
    result
}

fn pin_values(
    rows: &mut BTreeMap<String, String>,
    name: &str,
    call64: impl Fn(f64) -> u64,
    call32: impl Fn(f32) -> u32,
) {
    for (point, base) in [1.125_f64, 2.75, 7.375].into_iter().enumerate() {
        rows.insert(
            format!("bits {name} f64 {point}"),
            format!("{:016x}", call64(base)),
        );
    }
    for (point, base) in [1.125_f32, 2.75, 7.375].into_iter().enumerate() {
        rows.insert(
            format!("bits {name} f32 {point}"),
            format!("{:08x}", call32(base)),
        );
    }
}

fn helper_snapshot(rows: &mut BTreeMap<String, String>) {
    macro_rules! helpers {
        ($t:ty, $base:expr) => {
            for (point, value) in [$base, 2.75, 7.375].into_iter().enumerate() {
                let base: $t = value;
                let (mantissa, exponent) = <$t as ricemath_dimensional::Float>::frexp(base);
                let outputs = [
                    (
                        "abs",
                        format!(
                            "{:x}",
                            <$t as ricemath_dimensional::Float>::abs(base).to_bits()
                        ),
                    ),
                    (
                        "sqrt",
                        format!(
                            "{:x}",
                            <$t as ricemath_dimensional::Float>::sqrt(base).to_bits()
                        ),
                    ),
                    ("frexp", format!("{:x},{exponent}", mantissa.to_bits())),
                    (
                        "ldexp",
                        format!(
                            "{:x}",
                            <$t as ricemath_dimensional::Float>::ldexp(base, 3).to_bits()
                        ),
                    ),
                    (
                        "from_f64",
                        format!(
                            "{:x}",
                            <$t as ricemath_dimensional::Float>::from_f64(f64::from(base))
                                .to_bits()
                        ),
                    ),
                    (
                        "to_f64",
                        format!(
                            "{:x}",
                            <$t as ricemath_dimensional::Float>::to_f64(base).to_bits()
                        ),
                    ),
                    (
                        "is_finite",
                        <$t as ricemath_dimensional::Float>::is_finite(base).to_string(),
                    ),
                ];
                for (name, bits) in outputs {
                    rows.insert(
                        format!("bits Float::{name} {} {point}", stringify!($t)),
                        bits,
                    );
                }
            }
        };
    }
    helpers!(f64, 1.125_f64);
    helpers!(f32, 1.125_f32);
}

fn snapshot() -> BTreeMap<String, String> {
    let mut rows = signatures();
    helper_snapshot(&mut rows);
    macro_rules! pin {
        ($module:ident::$name:ident, $($arg:ident),+) => {
            pin_values(&mut rows, stringify!($name), |base: f64| {
                let mut offset = 0.0;
                $(let $arg = { offset += 0.125; base + offset };)+
                let _ = offset;
                ricemath_dimensional::$module::$name($($arg),+).unwrap().to_bits()
            }, |base: f32| {
                let mut offset = 0.0;
                $(let $arg = { offset += 0.125; base + offset };)+
                let _ = offset;
                ricemath_dimensional::$module::$name($($arg),+).unwrap().to_bits()
            });
        };
    }
    pin!(flow::reynolds, rho, v, l, mu);
    pin!(flow::reynolds_kinematic, v, l, nu);
    pin!(flow::mach, v, c);
    pin!(flow::froude, v, g, l);
    pin!(flow::euler, dp, rho, v);
    pin!(forces::strouhal, f, l, v);
    pin!(forces::knudsen, lambda, l);
    pin!(forces::weber, rho, v, l, sigma);
    pin!(forces::capillary, mu, v, sigma);
    pin!(forces::bond, drho, g, l, sigma);
    pin!(forces::archimedes, rho, drho, g, l, mu);
    pin!(forces::galilei, g, l, nu);
    pin!(forces::morton, g, mu, drho, rho, sigma);
    pin!(forces::ohnesorge, mu, rho, sigma, l);
    pin!(forces::dean, rho, v, d, mu, dc);
    pin!(forces::rossby, v, f, l);
    pin!(forces::ekman, nu, f, l);
    pin!(forces::cauchy, rho, v, k_bulk);
    pin!(forces::stokes_number, tau, v, l);
    pin!(forces::hartmann, b, l, sigma_e, mu);
    pin!(heat::prandtl, cp, mu, k);
    pin!(heat::nusselt, h, l, k);
    pin!(heat::biot, h, l, k);
    pin!(heat::peclet, v, l, alpha);
    pin!(heat::stanton, h, rho, v, cp);
    pin!(heat::fourier, alpha, t, l);
    pin!(heat::jakob, cp, dt, h_fg);
    pin!(heat::stefan, cp, dt, l_f);
    pin!(heat::graetz, v, d, x, alpha);
    pin!(heat::boiling, q, mass_flux, h_fg);
    pin!(mass::schmidt, nu, d);
    pin!(mass::sherwood, hm, l, d);
    pin!(mass::lewis, alpha, d);
    pin!(mass::mass_peclet, v, l, d);
    pin!(mass::damkohler, k, l, v);
    pin!(mass::thiele_modulus, l, k, d);
    pin!(mass::mass_stanton, hm, v);
    pin!(mass::mass_biot, hm, l, d);
    pin!(convection::grashof, g, beta, dt, l, nu);
    pin!(convection::rayleigh, g, beta, dt, l, nu, alpha);
    pin!(convection::richardson, g, beta, dt, l, v);
    pin!(convection::eckert, v, cp, dt);
    rows
}

fn differences(baseline: &str, actual: &BTreeMap<String, String>) -> Vec<String> {
    baseline
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
        .filter_map(|line| {
            let (key, value) = line.split_once('\t').unwrap();
            (actual.get(key).map(String::as_str) != Some(value)).then(|| key.to_owned())
        })
        .collect()
}

#[test]
fn pinned_signatures_and_bits() {
    // Given the plain baseline, when signatures and calls are read, then every pin still matches.
    let baseline = fs::read_to_string("tests/data/plain_api.txt").unwrap();
    assert_ne!(baseline, "");
    let changed = differences(&baseline, &snapshot());
    assert!(
        changed.is_empty(),
        "plain API changed or missing: {changed:?}"
    );
}

#[test]
fn changed_or_missing_pins_name_the_function() {
    // Given altered and missing pins, when compared, then diagnostics identify their functions.
    let baseline = "rust flow::mach\told signature\nbits mach f64 0\told bits\nc missing\tabsent\n";
    let actual = BTreeMap::from([
        ("rust flow::mach".to_owned(), "new signature".to_owned()),
        ("bits mach f64 0".to_owned(), "new bits".to_owned()),
        ("rust new_function".to_owned(), "allowed".to_owned()),
    ]);
    assert_eq!(
        differences(baseline, &actual),
        ["rust flow::mach", "bits mach f64 0", "c missing"]
    );
    assert_eq!(
        differences("rust new_function\tallowed\n", &actual).len(),
        0
    );
}

#[test]
fn scope_covers_public_functions() {
    // Given the scope page, when compared with source declarations, then each has one decision.
    let page = fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    for (declaration, signature) in signatures() {
        let Some(key) = declaration.strip_prefix("rust ") else {
            continue;
        };
        let marker = format!("| `{key}` | ");
        let rows: Vec<_> = page
            .lines()
            .filter(|line| line.starts_with(&marker))
            .collect();
        assert_eq!(rows.len(), 1, "scope row for {key}");
        let decision = rows[0].split('|').nth(2).unwrap().trim();
        if signature.contains("<T: Float>") && !signature.contains('[') {
            assert_eq!(decision, "in scope", "real scalar {key}");
            let args = signature
                .split('(')
                .nth(1)
                .unwrap()
                .split(')')
                .next()
                .unwrap();
            for arg in args.split(',').filter(|a| !a.trim().is_empty()) {
                let name = arg.split(':').next().unwrap().trim();
                assert!(
                    rows[0].contains(&format!("{name} ")),
                    "input limit for {key}::{name}"
                );
            }
        } else {
            assert!(
                decision
                    .strip_prefix("out: ")
                    .is_some_and(|r| !r.is_empty()),
                "reason for {key}"
            );
        }
    }
}

#[test]
fn dump_plain_snapshot() {
    println!("BEGIN PLAIN SNAPSHOT");
    for (key, value) in snapshot() {
        println!("{key}\t{value}");
    }
    println!("END PLAIN SNAPSHOT");
}

#[test]
fn libm_version_is_exact() {
    let manifest = fs::read_to_string("Cargo.toml").unwrap();
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .unwrap();
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
}

// The functions below have no bit pin: the result is not one float. Each signature is pinned in
// tests/data/plain_api.txt, and tests/replay_guard.rs and tests/edge_inputs.rs run them.
// not here: catalog: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: catalog_len: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: default_repeating: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: dimension_power: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: dimension_product: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: dimension_quotient: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: echelon_form: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: error_kind: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: error_kind_name: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: format_dimension: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: is_repeating_set: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: note_text: a text function of the uncertain C header, tested in tests/capi_uncertain_abi.rs
// not here: nullspace_basis: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: parse_dimension: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: pi_groups: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: pi_value: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: product_dimension: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: prototype_value: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rank: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rational_checked_add: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rational_checked_div: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rational_checked_mul: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rational_checked_neg: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rational_checked_sub: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: rational_new: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: repeating_by_preference: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: version: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: is_dimensionless: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: power: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: product: signature pinned in tests/data/plain_api.txt, result is not a float
// not here: quotient: signature pinned in tests/data/plain_api.txt, result is not a float
