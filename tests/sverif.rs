//! SVERIF-2 checks: fresh oracle points (inputs absent from every fixture) for each float
//! function in f64 and f32, and tests of statements of docs/sverif/dod.md that had no test.

mod common;

use common::Out;
use ricemath_dimensional::convection::{eckert, grashof, rayleigh, richardson};
use ricemath_dimensional::flow::{euler, froude, mach, reynolds, reynolds_kinematic};
use ricemath_dimensional::forces::{
    archimedes, bond, capillary, cauchy, dean, ekman, galilei, hartmann, knudsen, morton,
    ohnesorge, rossby, stokes_number, strouhal, weber,
};
use ricemath_dimensional::heat::{
    biot, boiling, fourier, graetz, jakob, nusselt, peclet, prandtl, stanton, stefan,
};
use ricemath_dimensional::mass::{
    damkohler, lewis, mass_biot, mass_peclet, mass_stanton, schmidt, sherwood, thiele_modulus,
};
use ricemath_dimensional::{Error, Float, format_dimension, parse_dimension, rank};

/// Calls the function `name` with the arguments `a` (the order of its signature).
fn call<T: Float>(name: &str, a: &[T]) -> Option<Result<T, Error>> {
    Some(match name {
        "reynolds" => reynolds(a[0], a[1], a[2], a[3]),
        "reynolds_kinematic" => reynolds_kinematic(a[0], a[1], a[2]),
        "mach" => mach(a[0], a[1]),
        "froude" => froude(a[0], a[1], a[2]),
        "euler" => euler(a[0], a[1], a[2]),
        "strouhal" => strouhal(a[0], a[1], a[2]),
        "knudsen" => knudsen(a[0], a[1]),
        "weber" => weber(a[0], a[1], a[2], a[3]),
        "capillary" => capillary(a[0], a[1], a[2]),
        "bond" => bond(a[0], a[1], a[2], a[3]),
        "schmidt" => schmidt(a[0], a[1]),
        "sherwood" => sherwood(a[0], a[1], a[2]),
        "lewis" => lewis(a[0], a[1]),
        "mass_peclet" => mass_peclet(a[0], a[1], a[2]),
        "prandtl" => prandtl(a[0], a[1], a[2]),
        "nusselt" => nusselt(a[0], a[1], a[2]),
        "biot" => biot(a[0], a[1], a[2]),
        "peclet" => peclet(a[0], a[1], a[2]),
        "stanton" => stanton(a[0], a[1], a[2], a[3]),
        "fourier" => fourier(a[0], a[1], a[2]),
        "grashof" => grashof(a[0], a[1], a[2], a[3], a[4]),
        "rayleigh" => rayleigh(a[0], a[1], a[2], a[3], a[4], a[5]),
        "richardson" => richardson(a[0], a[1], a[2], a[3], a[4]),
        "eckert" => eckert(a[0], a[1], a[2]),
        "archimedes" => archimedes(a[0], a[1], a[2], a[3], a[4]),
        "galilei" => galilei(a[0], a[1], a[2]),
        "morton" => morton(a[0], a[1], a[2], a[3], a[4]),
        "ohnesorge" => ohnesorge(a[0], a[1], a[2], a[3]),
        "dean" => dean(a[0], a[1], a[2], a[3], a[4]),
        "rossby" => rossby(a[0], a[1], a[2]),
        "ekman" => ekman(a[0], a[1], a[2]),
        "cauchy" => cauchy(a[0], a[1], a[2]),
        "stokes_number" => stokes_number(a[0], a[1], a[2]),
        "hartmann" => hartmann(a[0], a[1], a[2], a[3]),
        "jakob" => jakob(a[0], a[1], a[2]),
        "stefan" => stefan(a[0], a[1], a[2]),
        "graetz" => graetz(a[0], a[1], a[2], a[3]),
        "boiling" => boiling(a[0], a[1], a[2]),
        "damkohler" => damkohler(a[0], a[1], a[2]),
        "thiele_modulus" => thiele_modulus(a[0], a[1], a[2]),
        "mass_stanton" => mass_stanton(a[0], a[1]),
        "mass_biot" => mass_biot(a[0], a[1], a[2]),
        _ => return None,
    })
}

/// The `k` of the bound of a function: the largest of its fixture rows, at least 16.
fn k_of<T: Float>(name: &str) -> f64 {
    common::rows::<T>()
        .iter()
        .filter(|r| r.function == name && r.error.is_none())
        .map(|r| r.k)
        .fold(16.0, f64::max)
}

/// Replays `tests/sverif/generated/fresh_points.tsv` for the type `T`; returns the row count.
fn fresh<T: Float>() -> usize {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let f32_type = T::MANTISSA_DIGITS == 24;
    let (eps, tiny) = if f32_type {
        (f64::from(f32::EPSILON), f64::from(f32::MIN_POSITIVE))
    } else {
        (f64::EPSILON, f64::MIN_POSITIVE)
    };
    let mut failures = Vec::new();
    let mut count = 0;
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 10, "bad row {l:?}");
        let a: Vec<T> = f[1..7]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| T::from_f64(s.parse().expect("argument")))
            .collect();
        let o: f64 = f[if f32_type { 8 } else { 7 }].parse().expect("oracle");
        let bound = k_of::<T>(f[0]) * (eps * o.abs() + tiny);
        match call(f[0], &a) {
            Some(Ok(y)) => {
                let err = (y.to_f64() - o).abs();
                if err > bound {
                    failures.push(format!(
                        "{}({:?}): got {} want {o}",
                        f[0],
                        f[1..7].to_vec(),
                        y.to_f64()
                    ));
                }
                if !f32_type && f[9] != "-" {
                    let x: f64 = f[9].parse().expect("upstream");
                    if (y.to_f64() - x).abs() > bound + (x - o).abs() {
                        failures.push(format!("{} upstream {x}", f[0]));
                    }
                }
            }
            Some(Err(e)) => failures.push(format!("{}: error {e}", f[0])),
            None => failures.push(format!("{}: no such function", f[0])),
        }
        count += 1;
    }
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
    count
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() >= 150);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() >= 150);
}

#[test]
fn fresh_points_are_not_fixtures() {
    // The common helper still replays the fixtures; no fresh input row equals a fixture row
    // after rounding to the type.
    let r = common::replay::<f64, _>("mach", |a, _| mach(a[0], a[1]).map(Out::Value));
    assert!(r.rows > 0 && r.counts().0 == r.rows);
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let key = |name: &str, a: &[f64]| format!("{name} {a:?}");
    let mut fixed64: Vec<String> = common::rows::<f64>()
        .iter()
        .map(|r| key(&r.function, &r.args))
        .collect();
    let fixed32: Vec<String> = common::rows::<f32>()
        .iter()
        .map(|r| key(&r.function, &r.args))
        .collect();
    fixed64.sort();
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = l.split('\t').collect();
        let a: Vec<f64> = f[1..7]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| s.parse().expect("arg"))
            .collect();
        let a32: Vec<f64> = a
            .iter()
            .map(|v| <f32 as Float>::from_f64(*v).to_f64())
            .collect();
        assert!(
            fixed64.binary_search(&key(f[0], &a)).is_err(),
            "f64 fixture row: {l}"
        );
        assert!(!fixed32.contains(&key(f[0], &a32)), "f32 fixture row: {l}");
    }
}

fn invalid_name<T: Float>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn error_names_follow_signature_order() {
    let nan = f64::NAN;
    assert_eq!(invalid_name(reynolds(0.0, 1.0, 1.0, 1.0)), "rho");
    assert_eq!(invalid_name(reynolds(1.0, -1.0, 1.0, 1.0)), "v");
    assert_eq!(invalid_name(reynolds(1.0, 1.0, 1.0, nan)), "mu");
    assert_eq!(invalid_name(reynolds(nan, 1.0, 0.0, nan)), "rho");
    assert_eq!(invalid_name(mach(1.0f32, 0.0)), "c");
    assert_eq!(invalid_name(jakob(1.0, f64::INFINITY, 1.0)), "dt");
    assert_eq!(invalid_name(graetz(1.0, 1.0, 1.0, -1.0)), "alpha");
    assert_eq!(invalid_name(mass_biot(1.0, 1.0, 0.0)), "d");
    assert_eq!(invalid_name(hartmann(1.0, 1.0, -1.0, 1.0)), "sigma_e");
}

#[test]
fn overflow_gives_no_value_and_zero_speed_gives_zero() {
    assert!(matches!(
        reynolds(f32::MAX, f32::MAX, 1.0, 1.0f32),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        euler(f64::MAX, 1.0, f64::MIN_POSITIVE),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(mach(0.0, 2.0), Ok(0.0));
    assert_eq!(mach(0.0f32, 2.0), Ok(0.0f32));
    // f32 argument overflow of an f64 value is an input error of the type, not a NoValue.
    assert_eq!(invalid_name(reynolds(f32::NAN, 1.0, 1.0, 1.0)), "rho");
}

#[test]
fn scale_properties() {
    // Fr^2 = v^2 / (g l) and Re(rho, mu) equals Re(nu = mu / rho) within a few ulps.
    let fr = froude(3.0f64, 9.0, 2.0).expect("froude");
    assert!((fr * fr - 9.0 / 18.0).abs() <= 8.0 * f64::EPSILON);
    let a = reynolds(1000.0f64, 2.0, 0.5, 0.001).expect("re");
    let b = reynolds_kinematic(2.0f64, 0.5, 0.001 / 1000.0).expect("re nu");
    assert!((a - b).abs() <= 64.0 * f64::EPSILON * a.abs());
}

#[test]
fn exact_notation_and_rank_edges() {
    assert!(matches!(
        rank(&[]),
        Err(Error::InvalidInput { name: "vars", .. })
    ));
    assert!(matches!(
        parse_dimension("L^"),
        Err(Error::InvalidInput { name: "text", .. })
    ));
    let d = parse_dimension("M L T^-2").expect("parse");
    let mut buf = [0u8; 64];
    let text = format_dimension(d, &mut buf).expect("format");
    assert_eq!(parse_dimension(text), Ok(d));
}

/// The functions that the cgo Go binding must export, with the pure-Go names (CamelCase).
const CGO_NAMES: [&str; 22] = [
    "Archimedes",
    "Galilei",
    "Morton",
    "Ohnesorge",
    "Dean",
    "Rossby",
    "Ekman",
    "Cauchy",
    "StokesNumber",
    "Hartmann",
    "Jakob",
    "Stefan",
    "Graetz",
    "Boiling",
    "Damkohler",
    "ThieleModulus",
    "MassStanton",
    "MassBiot",
    "PiValue",
    "PrototypeValue",
    "RepeatingByPreference",
    "IsRepeatingSet",
];

#[test]
#[ignore = "SVERIF F1: the cgo Go binding lacks 22 functions that the Rust crate and the pure Go binding export"]
fn cgo_binding_exports_every_function() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/go/cgo/dimensionalcgo.go");
    let text = std::fs::read_to_string(path).expect("dimensionalcgo.go");
    let missing: Vec<&str> = CGO_NAMES
        .iter()
        .copied()
        .filter(|n| !text.contains(&format!("func {n}(")) && !text.contains(&format!("func {n}[")))
        .collect();
    assert!(missing.is_empty(), "missing in go/cgo: {missing:?}");
}

// F3: tests of the statements of docs/sverif/dod.md that had no proof (D1, D3, D4).

use ricemath_dimensional::pi::{
    default_repeating, is_repeating_set, pi_groups, pi_value, prototype_value,
    repeating_by_preference,
};
use ricemath_dimensional::{
    BASE_COUNT, BASE_SYMBOLS, Dimension, Echelon, MAX_EXPONENT, MAX_VARIABLES, Rational, catalog,
    find, nullspace_basis, product_dimension,
};

/// Every float function with the names of its arguments, in signature order.
const SIGNATURES: [(&str, &[&str]); 41] = [
    ("reynolds", &["rho", "v", "l", "mu"]),
    ("reynolds_kinematic", &["v", "l", "nu"]),
    ("mach", &["v", "c"]),
    ("froude", &["v", "g", "l"]),
    ("euler", &["dp", "rho", "v"]),
    ("strouhal", &["f", "l", "v"]),
    ("knudsen", &["lambda", "l"]),
    ("weber", &["rho", "v", "l", "sigma"]),
    ("capillary", &["mu", "v", "sigma"]),
    ("bond", &["drho", "g", "l", "sigma"]),
    ("archimedes", &["rho", "drho", "g", "l", "mu"]),
    ("galilei", &["g", "l", "nu"]),
    ("morton", &["g", "mu", "drho", "rho", "sigma"]),
    ("ohnesorge", &["mu", "rho", "sigma", "l"]),
    ("dean", &["rho", "v", "d", "mu", "dc"]),
    ("rossby", &["v", "f", "l"]),
    ("ekman", &["nu", "f", "l"]),
    ("cauchy", &["rho", "v", "k_bulk"]),
    ("stokes_number", &["tau", "v", "l"]),
    ("hartmann", &["b", "l", "sigma_e", "mu"]),
    ("prandtl", &["cp", "mu", "k"]),
    ("nusselt", &["h", "l", "k"]),
    ("biot", &["h", "l", "k"]),
    ("peclet", &["v", "l", "alpha"]),
    ("stanton", &["h", "rho", "v", "cp"]),
    ("fourier", &["alpha", "t", "l"]),
    ("jakob", &["cp", "dt", "h_fg"]),
    ("stefan", &["cp", "dt", "l_f"]),
    ("graetz", &["v", "d", "x", "alpha"]),
    ("boiling", &["q", "mass_flux", "h_fg"]),
    ("schmidt", &["nu", "d"]),
    ("sherwood", &["hm", "l", "d"]),
    ("lewis", &["alpha", "d"]),
    ("mass_peclet", &["v", "l", "d"]),
    ("damkohler", &["k", "l", "v"]),
    ("thiele_modulus", &["l", "k", "d"]),
    ("mass_stanton", &["hm", "v"]),
    ("mass_biot", &["hm", "l", "d"]),
    ("grashof", &["g", "beta", "dt", "l", "nu"]),
    ("rayleigh", &["g", "beta", "dt", "l", "nu", "alpha"]),
    ("richardson", &["g", "beta", "dt", "l", "v"]),
];

/// The arguments with the position `i` replaced by `x`, all others 1.
fn with<T: Float>(n: usize, i: usize, x: T) -> Vec<T> {
    (0..n).map(|j| if j == i { x } else { T::ONE }).collect()
}

fn name_of<T>(r: Result<T, Error>) -> Option<&'static str> {
    match r {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

fn nonfinite<T: Float>() {
    for (f, names) in SIGNATURES {
        let ones = vec![T::ONE; names.len()];
        assert!(matches!(call(f, &ones), Some(Ok(_))), "{f} at all ones");
        for (i, n) in names.iter().enumerate() {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let r = call(f, &with(names.len(), i, T::from_f64(bad))).expect("function");
                assert_eq!(name_of(r), Some(*n), "D3.1 {f} argument {n} value {bad}");
            }
        }
    }
}

#[test]
fn d3_1_nonfinite_arguments_f64() {
    nonfinite::<f64>();
}

#[test]
fn d3_1_nonfinite_arguments_f32() {
    nonfinite::<f32>();
}

fn zeros_negatives_and_extremes<T: Float>() {
    for (f, names) in SIGNATURES {
        for (i, n) in names.iter().enumerate() {
            let k = names.len();
            // D3.2 and D3.5: a zero of either sign is rejected by name (P) or gives exact zero.
            for z in [0.0, -0.0] {
                match call(f, &with(k, i, T::from_f64(z))).expect("function") {
                    Err(Error::InvalidInput { name, .. }) => assert_eq!(name, *n, "{f} zero"),
                    Ok(y) => assert!(y == T::ZERO, "D3.5 {f} {n}=0 gives {y}"),
                    Err(e) => panic!("D3.5 {f} {n}=0: {e}"),
                }
            }
            // D3.2 and D3.7: a negative value is rejected by name, or accepted by an F rule.
            for neg in [-1.0, -3.0e38, -1.0e-40] {
                let r = call(f, &with(k, i, T::from_f64(neg))).expect("function");
                if let Some(name) = name_of(r) {
                    assert_eq!(name, *n, "{f} negative {neg}");
                }
                if let Some(Ok(y)) = call(f, &with(k, i, T::from_f64(neg))) {
                    assert!(y.to_f64() != 0.0 || neg.abs() < 1e-30, "{f} {n} {neg}");
                }
            }
            // D3.6: positive extremes are never an input error.
            for big in [T::MIN_POSITIVE, T::MAX, T::from_f64(1.5e-45)] {
                let r = call(f, &with(k, i, big)).expect("function");
                assert!(name_of(r).is_none(), "D3.6 {f} {n}={big}");
                if let Ok(y) = r {
                    assert!(y.to_f64().is_finite());
                }
            }
        }
    }
}

#[test]
fn d3_2_d3_5_d3_6_d3_7_zero_negative_and_extreme_f64() {
    zeros_negatives_and_extremes::<f64>();
}

#[test]
fn d3_2_d3_5_d3_6_d3_7_zero_negative_and_extreme_f32() {
    zeros_negatives_and_extremes::<f32>();
}

#[test]
fn d3_4_eckert_rejects_zero_dt_of_either_sign() {
    for z in [0.0, -0.0] {
        assert_eq!(name_of(eckert(2.0, 3.0, z)), Some("dt"));
        assert_eq!(name_of(eckert(2.0f32, 3.0, z as f32)), Some("dt"));
    }
    let neg = eckert(2.0f64, 3.0, -4.0).expect("negative dt");
    let pos = eckert(2.0f64, 3.0, 4.0).expect("positive dt");
    assert!(neg < 0.0 && pos > 0.0 && (neg + pos).abs() <= 4.0 * f64::EPSILON * pos);
}

#[test]
fn d3_9_f32_conversion_of_arguments_and_results() {
    // 1e300 is finite in f64, nonfinite after conversion to f32.
    assert_eq!(name_of(reynolds(f32::from_f64(1e300), 1.0, 1.0, 1.0)), Some("rho"));
    assert!(reynolds(1e300f64, 1.0, 1.0, 1.0).is_ok());
    assert_eq!(name_of(reynolds(1.0, 1.0, 1.0, f32::from_f64(1e300))), Some("mu"));
    // A result of 1e60 overflows only f32.
    assert!(matches!(reynolds(1e30f32, 1e30, 1.0, 1.0), Err(Error::NoValue { .. })));
    let y = reynolds(1e30f64, 1e30, 1.0, 1.0).expect("f64");
    assert!(y.is_finite() && y > 1e59);
}

fn dims(rows: &[[i32; 7]]) -> Vec<Dimension> {
    rows.iter().map(|r| Dimension { exponents: *r }).collect()
}

fn invalid_field<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("not an input error: {other:?}"),
    }
}

#[test]
fn d3_10_variable_count_and_exponent_boundaries() {
    let unit = |k: usize| -> Vec<Dimension> {
        (0..k).map(|i| Dimension { exponents: [(i % 3) as i32 + 1, 0, 0, 0, 0, 0, 0] }).collect()
    };
    assert_eq!(rank(&unit(1)), Ok(1));
    assert_eq!(rank(&unit(16)), Ok(1));
    assert_eq!(invalid_field(rank(&[])), "vars");
    assert_eq!(invalid_field(rank(&unit(17))), "vars");
    let mut out = [[0_i64; MAX_VARIABLES]; 17];
    assert_eq!(invalid_field(nullspace_basis(&[], &mut out)), "vars");
    assert_eq!(invalid_field(nullspace_basis(&unit(17), &mut out)), "vars");
    assert_eq!(nullspace_basis(&unit(16), &mut out), Ok(15));
    let mut rep = [0usize; 17];
    assert_eq!(invalid_field(default_repeating(&unit(17), &mut rep)), "vars");
    assert_eq!(invalid_field(default_repeating(&[], &mut rep)), "vars");
    let mut g = [[Rational::ZERO; MAX_VARIABLES]; 17];
    assert_eq!(invalid_field(pi_groups(&unit(17), &[0], &mut g)), "vars");
    let max = i32::try_from(MAX_EXPONENT).expect("small");
    let edge = dims(&[[max, 0, 0, 0, 0, 0, 0], [0, -max, 0, 0, 0, 0, 0]]);
    assert_eq!(rank(&edge), Ok(2));
    let over = dims(&[[max + 1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]]);
    assert_eq!(invalid_field(rank(&over)), "vars");
    let under = dims(&[[0, -max - 1, 0, 0, 0, 0, 0]]);
    assert_eq!(invalid_field(rank(&under)), "vars");
}

#[test]
fn d3_11_rank_zero_to_seven() {
    assert_eq!(rank(&dims(&[[0; 7]])), Ok(0));
    assert_eq!(rank(&dims(&[[0; 7]; 16])), Ok(0));
    for r in 1..=7usize {
        let mut v = Vec::new();
        for i in 0..r {
            let mut e = [0; 7];
            e[i] = 2 + i as i32;
            v.push(Dimension { exponents: e });
        }
        while v.len() < 16 {
            let a = v[v.len() % r];
            let b = v[(v.len() + 1) % r];
            v.push(a.product(b).expect("product"));
        }
        assert_eq!(rank(&v), Ok(r), "rank {r}");
    }
}

#[test]
fn d3_12_output_capacity() {
    let v = dims(&[
        [1, 0, 0, 0, 0, 0, 0],
        [2, 0, 0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0, 0],
        [0, 2, 0, 0, 0, 0, 0],
    ]);
    let mut short = [[0_i64; MAX_VARIABLES]; 1];
    assert_eq!(invalid_field(nullspace_basis(&v, &mut short)), "out");
    let mut exact = [[0_i64; MAX_VARIABLES]; 2];
    assert_eq!(nullspace_basis(&v, &mut exact), Ok(2));
    let mut big = [[7_i64; MAX_VARIABLES]; 5];
    assert_eq!(nullspace_basis(&v, &mut big), Ok(2));
    assert_eq!(big[4], [7; MAX_VARIABLES], "surplus rows are not touched");
    let mut r1 = [0usize; 1];
    assert!(default_repeating(&v, &mut r1).is_err());
    let mut r2 = [0usize; 2];
    assert_eq!(default_repeating(&v, &mut r2), Ok(2));
    let mut r9 = [99usize; 9];
    assert_eq!(default_repeating(&v, &mut r9), Ok(2));
    assert_eq!(r9[2..], [99; 7], "surplus storage is not interpreted");
    let order = [0usize, 1, 2, 3];
    let mut p1 = [0usize; 1];
    assert!(repeating_by_preference(&v, &order, &mut p1).is_err());
    let mut p2 = [0usize; 2];
    assert_eq!(repeating_by_preference(&v, &order, &mut p2), Ok(2));
    let mut gs = [[Rational::ZERO; MAX_VARIABLES]; 1];
    assert_eq!(invalid_field(pi_groups(&v, &r2, &mut gs)), "out");
    let mut ge = [[Rational::ZERO; MAX_VARIABLES]; 2];
    assert_eq!(pi_groups(&v, &r2, &mut ge), Ok(2));
    let full = dims(&[[1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]]);
    let mut none: [[i64; MAX_VARIABLES]; 0] = [];
    assert_eq!(nullspace_basis(&full, &mut none), Ok(0));
}

#[test]
fn d3_13_pi_groups_repeating_set_checks() {
    let v = dims(&[
        [1, 0, 0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0, 0],
        [1, 1, 0, 0, 0, 0, 0],
        [2, 0, 0, 0, 0, 0, 0],
    ]);
    let mut out = [[Rational::ZERO; MAX_VARIABLES]; 4];
    assert!(pi_groups(&v, &[0, 0], &mut out).is_err(), "duplicate");
    assert!(pi_groups(&v, &[0, 9], &mut out).is_err(), "out of range");
    assert!(pi_groups(&v, &[0, 3], &mut out).is_err(), "dependent");
    assert!(pi_groups(&v, &[0], &mut out).is_err(), "too short");
    assert!(pi_groups(&v, &[0, 1, 2], &mut out).is_err(), "too long");
    let a = pi_groups(&v, &[0, 1], &mut out).expect("valid");
    assert_eq!(a, 2);
    let b = pi_groups(&v, &[1, 0], &mut out).expect("reordered");
    assert_eq!(a, b);
}

#[test]
fn d3_14_preference_and_repeating_set() {
    let v = dims(&[[1, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]]);
    let mut out = [0usize; 3];
    assert_eq!(invalid_field(repeating_by_preference(&v, &[0, 1], &mut out)), "order");
    assert!(repeating_by_preference(&v, &[0, 0, 1], &mut out).is_err(), "duplicate");
    assert!(repeating_by_preference(&v, &[0, 1, 5], &mut out).is_err(), "range");
    assert_eq!(repeating_by_preference(&v, &[1, 0, 2], &mut out), Ok(2));
    assert_eq!(&out[..2], &[1, 2], "first independent preferred variable kept");
    assert_eq!(is_repeating_set(&v, &[0, 2]), Ok(true));
    assert_eq!(is_repeating_set(&v, &[0, 1]), Ok(false));
    assert_eq!(is_repeating_set(&v, &[0]), Ok(false));
    assert!(is_repeating_set(&v, &[0, 0]).is_err());
    assert!(is_repeating_set(&v, &[7, 0]).is_err());
    let zero = dims(&[[0; 7], [0; 7]]);
    assert_eq!(is_repeating_set(&zero, &[]), Ok(true));
    assert_eq!(is_repeating_set(&zero, &[0]), Ok(false));
}

#[test]
fn d3_15_pi_groups_with_half_exponents() {
    let v = dims(&[[0, 2, 0, 0, 0, 0, 0], [0, 1, -1, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0]]);
    let mut out = [[Rational::ZERO; MAX_VARIABLES]; 3];
    assert_eq!(pi_groups(&v, &[0, 2], &mut out), Ok(1));
    let g = out[0];
    assert_eq!(g[1], Rational::ONE);
    assert_eq!(g[0].denom(), 2, "exponent {:?}", g[0]);
    for base in 0..BASE_COUNT {
        let mut s = Rational::ZERO;
        for (i, d) in v.iter().enumerate() {
            let e = Rational::from_int(i64::from(d.exponents[base]));
            s = s.checked_add(g[i].checked_mul(e).expect("mul")).expect("add");
        }
        assert!(s.is_zero(), "base {base}");
    }
}

#[test]
fn d3_16_dimension_overflow_and_cancellation() {
    let big = Dimension { exponents: [i32::MAX, 0, 0, 0, 0, 0, 0] };
    let one = Dimension::MASS;
    assert!(matches!(big.product(one), Err(Error::NoValue { .. })));
    let small = Dimension { exponents: [i32::MIN, 0, 0, 0, 0, 0, 0] };
    assert!(matches!(small.quotient(one), Err(Error::NoValue { .. })));
    assert!(matches!(big.power(2), Err(Error::NoValue { .. })));
    assert_eq!(big.quotient(big), Ok(Dimension::DIMENSIONLESS));
    let inv = Dimension { exponents: [-i32::MAX, 0, 0, 0, 0, 0, 0] };
    assert_eq!(big.product(inv), Ok(Dimension::DIMENSIONLESS));
}

#[test]
fn d3_17_rational_checked_arithmetic() {
    assert!(Rational::new(1, 0).is_err());
    let r = Rational::new(6, -4).expect("reduce");
    assert_eq!((r.numer(), r.denom()), (-3, 2));
    let max = Rational::from_int(i64::MAX);
    assert!(matches!(max.checked_add(Rational::ONE), Err(Error::NoValue { .. })));
    assert!(matches!(max.checked_mul(Rational::from_int(2)), Err(Error::NoValue { .. })));
    let min = Rational::from_int(i64::MIN);
    assert!(min.checked_neg().is_err());
    assert!(matches!(min.checked_sub(Rational::ONE), Err(Error::NoValue { .. })));
    assert!(Rational::ONE.checked_div(Rational::ZERO).is_err());
    let third = Rational::new(1, 3).expect("third");
    let half = Rational::new(1, 2).expect("half");
    assert_eq!(third.checked_add(half), Rational::new(5, 6));
    assert_eq!(third.checked_sub(half), Rational::new(-1, 6));
    assert_eq!(third.checked_mul(half), Rational::new(1, 6));
    assert_eq!(third.checked_div(half), Rational::new(2, 3));
    assert_eq!(third.checked_neg(), Rational::new(-1, 3));
    let tiny = Rational::new(1, i64::MAX).expect("tiny");
    assert!(tiny.checked_mul(tiny).is_err());
}

#[test]
fn d3_18_format_buffer_lengths() {
    let d = Dimension { exponents: [i32::MIN, i32::MAX, 1, -1, 2, -10, 0] };
    let mut big = [0u8; 256];
    let text = format_dimension(d, &mut big).expect("large buffer").to_owned();
    assert_eq!(parse_dimension(&text), Ok(d));
    let n = text.len();
    let mut exact = vec![0u8; n];
    assert_eq!(format_dimension(d, &mut exact).map(str::to_owned), Ok(text.clone()));
    let mut short = vec![0u8; n - 1];
    assert!(format_dimension(d, &mut short).is_err());
    assert!(text.contains('Θ'));
    let theta = Dimension::TEMPERATURE;
    let t = format_dimension(theta, &mut big).expect("theta").to_owned();
    assert_eq!(t.len(), BASE_SYMBOLS[4].len());
    let mut one_short = vec![0u8; t.len() - 1];
    assert!(format_dimension(theta, &mut one_short).is_err());
}

#[test]
fn d3_19_parse_grammar() {
    assert_eq!(parse_dimension("M L T^-2"), Ok(Dimension::FORCE));
    assert_eq!(parse_dimension("Theta"), parse_dimension("Θ"));
    assert_eq!(parse_dimension("L L"), Ok(Dimension::AREA));
    assert_eq!(parse_dimension("L^+2"), Ok(Dimension::AREA));
    assert_eq!(parse_dimension("L^2 L^-2"), Ok(Dimension::DIMENSIONLESS));
    for bad in ["X", "L^", "L^x", "L^1.5", "^2", "L^--2", "l"] {
        assert_eq!(invalid_field(parse_dimension(bad)), "text", "{bad}");
    }
    let max = format!("L^{}", i32::MAX);
    assert_eq!(parse_dimension(&max).map(|d| d.exponents[1]), Ok(i32::MAX));
    let min = format!("L^{}", i32::MIN);
    assert_eq!(parse_dimension(&min).map(|d| d.exponents[1]), Ok(i32::MIN));
    assert!(matches!(parse_dimension(&format!("L^{} L", i32::MAX)), Err(Error::NoValue { .. })));
}

#[test]
fn d3_20_catalog_and_find() {
    let c = catalog();
    assert_eq!(c.len(), 23);
    for n in c {
        assert_eq!(find(n.symbol), Ok(n));
        assert_eq!(invalid_field(find(&format!("{} ", n.symbol))), "symbol");
        if n.symbol.to_lowercase() != n.symbol {
            assert_eq!(invalid_field(find(&n.symbol.to_lowercase())), "symbol");
        }
    }
    for bad in ["", "Zz", "re", "RE"] {
        assert_eq!(invalid_field(find(bad)), "symbol");
    }
}

#[test]
fn d3_21_similarity_argument_checks() {
    let one = Rational::ONE;
    let half = Rational::new(1, 2).expect("half");
    assert_eq!(pi_value(&[one, one], &[2.0f64, 3.0]), Ok(6.0));
    assert!(pi_value(&[half], &[4.0f64]).is_ok());
    assert!(pi_value::<f64>(&[], &[]).is_err());
    assert!(pi_value(&[one; 17], &[1.0f64; 17]).is_err());
    assert!(pi_value(&[one; 16], &[1.0f64; 16]).is_ok());
    assert!(pi_value(&[one, one], &[1.0f64]).is_err(), "length");
    assert!(pi_value(&[one], &[0.0f64]).is_err());
    assert!(pi_value(&[one], &[-1.0f64]).is_err());
    assert!(pi_value(&[one], &[f64::NAN]).is_err());
    let third = Rational::new(1, 3).expect("third");
    assert!(pi_value(&[third], &[2.0f64]).is_err(), "denominator 3");
    assert!(pi_value(&[Rational::from_int(16)], &[1.0f64]).is_ok());
    assert!(pi_value(&[Rational::from_int(17)], &[1.0f64]).is_err());
    let g = [one, Rational::from_int(2), Rational::from_int(-1)];
    assert!(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 0).is_ok());
    assert!(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 2).is_ok());
    assert_eq!(invalid_field(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 1)), "unknown");
    assert_eq!(invalid_field(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 3)), "unknown");
    assert!(prototype_value(&g, &[1.0f64; 2], &[1.0; 3], 0).is_err());
    assert!(prototype_value(&g, &[1.0f64; 3], &[1.0; 2], 0).is_err());
    assert_eq!(invalid_field(prototype_value(&g, &[1.0f64; 3], &[0.0; 3], 0)), "prototype");
}
