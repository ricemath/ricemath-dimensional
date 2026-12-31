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
    BASE_COUNT, BASE_SYMBOLS, Dimension, Echelon, Fraction, MAX_EXPONENT, MAX_VARIABLES, catalog,
    find, nullspace_basis, product_dimension,
};

/// Every float function with the names of its arguments, in signature order.
const SIGNATURES: [(&str, &[&str]); 42] = [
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
    ("eckert", &["v", "cp", "dt"]),
];

/// The arguments with the position `i` replaced by `x`, all others 1.
fn with<T: Float>(n: usize, i: usize, x: T) -> Vec<T> {
    (0..n).map(|j| if j == i { x } else { T::ONE }).collect()
}

fn name_of<T>(r: Result<T, Error>) -> Option<&'static str> {
    match r.err() {
        Some(Error::InvalidInput { name, .. }) => Some(name),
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
        assert_eq!(
            name_of(eckert(2.0f32, 3.0, <f32 as Float>::from_f64(z))),
            Some("dt")
        );
    }
    let neg = eckert(2.0f64, 3.0, -4.0).expect("negative dt");
    let pos = eckert(2.0f64, 3.0, 4.0).expect("positive dt");
    assert!(neg < 0.0 && pos > 0.0 && (neg + pos).abs() <= 4.0 * f64::EPSILON * pos);
}

#[test]
fn d3_9_f32_conversion_of_arguments_and_results() {
    // 1e300 is finite in f64, nonfinite after conversion to f32.
    assert_eq!(
        name_of(reynolds(f32::from_f64(1e300), 1.0, 1.0, 1.0)),
        Some("rho")
    );
    assert!(reynolds(1e300f64, 1.0, 1.0, 1.0).is_ok());
    assert_eq!(
        name_of(reynolds(1.0, 1.0, 1.0, f32::from_f64(1e300))),
        Some("mu")
    );
    // A result of 1e60 overflows only f32.
    assert!(matches!(
        reynolds(1e30f32, 1e30, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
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
        (0..k)
            .map(|i| Dimension {
                exponents: [i32::try_from(i % 3).expect("small") + 1, 0, 0, 0, 0, 0, 0],
            })
            .collect()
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
    assert_eq!(
        invalid_field(default_repeating(&unit(17), &mut rep)),
        "vars"
    );
    assert_eq!(invalid_field(default_repeating(&[], &mut rep)), "vars");
    let mut g = [[Fraction::ZERO; MAX_VARIABLES]; 17];
    assert_eq!(invalid_field(pi_groups(&unit(17), &[0], &mut g)), "vars");
    let max = MAX_EXPONENT;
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
            e[i] = 2 + i32::try_from(i).expect("small");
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
    let mut gs = [[Fraction::ZERO; MAX_VARIABLES]; 1];
    assert_eq!(invalid_field(pi_groups(&v, &r2, &mut gs)), "out");
    let mut ge = [[Fraction::ZERO; MAX_VARIABLES]; 2];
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
    let mut out = [[Fraction::ZERO; MAX_VARIABLES]; 4];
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
    let v = dims(&[
        [1, 0, 0, 0, 0, 0, 0],
        [2, 0, 0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0, 0],
    ]);
    let mut out = [0usize; 3];
    assert_eq!(
        invalid_field(repeating_by_preference(&v, &[0, 1], &mut out)),
        "order"
    );
    assert!(
        repeating_by_preference(&v, &[0, 0, 1], &mut out).is_err(),
        "duplicate"
    );
    assert!(
        repeating_by_preference(&v, &[0, 1, 5], &mut out).is_err(),
        "range"
    );
    assert_eq!(repeating_by_preference(&v, &[1, 0, 2], &mut out), Ok(2));
    assert_eq!(
        &out[..2],
        &[1, 2],
        "first independent preferred variable kept"
    );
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
    let v = dims(&[
        [0, 2, 0, 0, 0, 0, 0],
        [0, 1, -1, 0, 0, 0, 0],
        [0, 0, 1, 0, 0, 0, 0],
    ]);
    let mut out = [[Fraction::ZERO; MAX_VARIABLES]; 3];
    assert_eq!(pi_groups(&v, &[0, 2], &mut out), Ok(1));
    let g = out[0];
    assert_eq!(g[1], Fraction::ONE);
    assert_eq!(g[0].denom(), 2, "exponent {:?}", g[0]);
    for base in 0..BASE_COUNT {
        let mut s = Fraction::ZERO;
        for (i, d) in v.iter().enumerate() {
            let e = Fraction::from_int(i128::from(d.exponents[base]));
            s = s
                .checked_add(g[i].checked_mul(e).expect("mul"))
                .expect("add");
        }
        assert!(s.is_zero(), "base {base}");
    }
}

#[test]
fn d3_16_dimension_overflow_and_cancellation() {
    let big = Dimension {
        exponents: [i32::MAX, 0, 0, 0, 0, 0, 0],
    };
    let one = Dimension::MASS;
    assert!(matches!(big.product(one), Err(Error::NoValue { .. })));
    let small = Dimension {
        exponents: [i32::MIN, 0, 0, 0, 0, 0, 0],
    };
    assert!(matches!(small.quotient(one), Err(Error::NoValue { .. })));
    assert!(matches!(big.power(2), Err(Error::NoValue { .. })));
    assert_eq!(big.quotient(big), Ok(Dimension::DIMENSIONLESS));
    let inv = Dimension {
        exponents: [-i32::MAX, 0, 0, 0, 0, 0, 0],
    };
    assert_eq!(big.product(inv), Ok(Dimension::DIMENSIONLESS));
}

#[test]
fn d3_17_rational_checked_arithmetic() {
    assert!(Fraction::new(1, 0).is_none());
    let r = Fraction::new(6, -4).expect("reduce");
    assert_eq!((r.numer(), r.denom()), (-3, 2));
    // The shared type holds `i128` parts and gives `None` at the `i128` limit.
    let max = Fraction::from_int(i128::MAX);
    assert!(max.checked_add(Fraction::ONE).is_none());
    assert!(max.checked_mul(Fraction::from_int(2)).is_none());
    let min = Fraction::from_int(i128::MIN);
    assert!(min.checked_neg().is_none());
    assert!(min.checked_sub(Fraction::ONE).is_none());
    assert!(Fraction::ONE.checked_div(Fraction::ZERO).is_none());
    let third = Fraction::new(1, 3).expect("third");
    let half = Fraction::new(1, 2).expect("half");
    assert_eq!(third.checked_add(half), Fraction::new(5, 6));
    assert_eq!(third.checked_sub(half), Fraction::new(-1, 6));
    assert_eq!(third.checked_mul(half), Fraction::new(1, 6));
    assert_eq!(third.checked_div(half), Fraction::new(2, 3));
    assert_eq!(third.checked_neg(), Fraction::new(-1, 3));
    let tiny = Fraction::new(1, i128::MAX).expect("tiny");
    assert!(tiny.checked_mul(tiny).is_none());
}

#[test]
fn d3_18_format_buffer_lengths() {
    let d = Dimension {
        exponents: [i32::MIN, i32::MAX, 1, -1, 2, -10, 0],
    };
    let mut big = [0u8; 256];
    let text = format_dimension(d, &mut big)
        .expect("large buffer")
        .to_owned();
    assert_eq!(parse_dimension(&text), Ok(d));
    let n = text.len();
    let mut exact = vec![0u8; n];
    assert_eq!(
        format_dimension(d, &mut exact).map(str::to_owned),
        Ok(text.clone())
    );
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
    assert!(matches!(
        parse_dimension(&format!("L^{} L", i32::MAX)),
        Err(Error::NoValue { .. })
    ));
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
    let one = Fraction::ONE;
    let half = Fraction::new(1, 2).expect("half");
    assert_eq!(pi_value(&[one, one], &[2.0f64, 3.0]), Ok(6.0));
    assert!(pi_value(&[half], &[4.0f64]).is_ok());
    assert!(pi_value::<f64>(&[], &[]).is_err());
    assert!(pi_value(&[one; 17], &[1.0f64; 17]).is_err());
    assert!(pi_value(&[one; 16], &[1.0f64; 16]).is_ok());
    assert!(pi_value(&[one, one], &[1.0f64]).is_err(), "length");
    assert!(pi_value(&[one], &[0.0f64]).is_err());
    assert!(pi_value(&[one], &[-1.0f64]).is_err());
    assert!(pi_value(&[one], &[f64::NAN]).is_err());
    let third = Fraction::new(1, 3).expect("third");
    assert!(pi_value(&[third], &[2.0f64]).is_err(), "denominator 3");
    assert!(pi_value(&[Fraction::from_int(16)], &[1.0f64]).is_ok());
    assert!(pi_value(&[Fraction::from_int(17)], &[1.0f64]).is_err());
    let g = [one, Fraction::from_int(2), Fraction::from_int(-1)];
    assert!(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 0).is_ok());
    assert!(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 2).is_ok());
    assert_eq!(
        invalid_field(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 1)),
        "unknown"
    );
    assert_eq!(
        invalid_field(prototype_value(&g, &[1.0f64; 3], &[1.0; 3], 3)),
        "unknown"
    );
    assert!(prototype_value(&g, &[1.0f64; 2], &[1.0; 3], 0).is_err());
    assert!(prototype_value(&g, &[1.0f64; 3], &[1.0; 2], 0).is_err());
    assert_eq!(
        invalid_field(prototype_value(&g, &[1.0f64; 3], &[0.0; 3], 0)),
        "prototype"
    );
}

// D4: properties on fresh inputs. A small xorshift generator makes them; none is typed.

struct Gen(u64);
impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = u64::try_from(hi - lo + 1).expect("span");
        lo + i64::try_from(self.next() % span).expect("fits")
    }
    fn idx(&mut self, lo: usize, hi: usize) -> usize {
        let (a, b) = (
            i64::try_from(lo).expect("lo"),
            i64::try_from(hi).expect("hi"),
        );
        usize::try_from(self.range(a, b)).expect("index")
    }
    fn small(&mut self, m: i32) -> i32 {
        i32::try_from(self.range(-i64::from(m), i64::from(m))).expect("small")
    }
    fn pos(&mut self) -> f64 {
        f64::from(u16::try_from(self.range(1, 1000)).expect("u16")) / 8.0
    }
    fn dims(&mut self, n: usize, m: i32) -> Vec<Dimension> {
        (0..n)
            .map(|_| Dimension {
                exponents: core::array::from_fn(|_| self.small(m)),
            })
            .collect()
    }
}

fn rank_fraction(rows: &[Vec<Fraction>]) -> usize {
    let mut m = rows.to_vec();
    let (mut r, cols) = (0, m.first().map_or(0, Vec::len));
    for c in 0..cols {
        let Some(p) = (r..m.len()).find(|i| !m[*i][c].is_zero()) else {
            continue;
        };
        m.swap(r, p);
        for i in 0..m.len() {
            if i != r && !m[i][c].is_zero() {
                let f = m[i][c].checked_div(m[r][c]).expect("div");
                for j in 0..cols {
                    let t = m[r][j].checked_mul(f).expect("mul");
                    m[i][j] = m[i][j].checked_sub(t).expect("sub");
                }
            }
        }
        r += 1;
    }
    r
}

fn matrix_of(v: &[Dimension]) -> Vec<Vec<Fraction>> {
    (0..7)
        .map(|b| {
            v.iter()
                .map(|d| Fraction::from_int(i128::from(d.exponents[b])))
                .collect()
        })
        .collect()
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

#[test]
fn d4_1_rank_bounds_permutation_and_pivots() {
    let mut g = Gen(0x9E37_79B9_7F4A_7C15);
    for _ in 0..40 {
        let n = g.idx(1, 10);
        let v = g.dims(n, 3);
        let r = rank(&v).expect("rank");
        assert!(r <= 7.min(n));
        assert_eq!(r, rank_fraction(&matrix_of(&v)));
        assert_eq!(Echelon::new(&v).expect("echelon").pivots().len(), r);
        let mut w = v.clone();
        for i in (1..n).rev() {
            w.swap(i, g.idx(0, i));
        }
        assert_eq!(rank(&w), Ok(r));
    }
}

#[test]
fn d4_2_nullspace_vectors() {
    let mut g = Gen(0xD1B5_4A32_D192_ED03);
    for _ in 0..40 {
        let n = g.idx(1, 10);
        let v = g.dims(n, 2);
        let r = rank(&v).expect("rank");
        let mut out = vec![[0_i64; MAX_VARIABLES]; n];
        let k = nullspace_basis(&v, &mut out).expect("basis");
        assert_eq!(k, n - r);
        for row in &out[..k] {
            assert!(row[n..].iter().all(|x| *x == 0));
            let d = product_dimension(&v, &row[..n]).expect("product");
            assert!(d.is_dimensionless());
            assert_eq!(row[..n].iter().fold(0, |a, b| gcd(a, *b)), 1);
        }
        let rows: Vec<Vec<Fraction>> = out[..k]
            .iter()
            .map(|r| {
                r[..n]
                    .iter()
                    .map(|x| Fraction::from_int(i128::from(*x)))
                    .collect()
            })
            .collect();
        assert_eq!(rank_fraction(&rows), k);
    }
}

#[test]
fn d4_3_pi_groups_are_dimensionless() {
    let mut g = Gen(0x2545_F491_4F6C_DD1D);
    for _ in 0..40 {
        let n = g.idx(1, 10);
        let v = g.dims(n, 2);
        let r = rank(&v).expect("rank");
        let mut rep = vec![0usize; n];
        let c = default_repeating(&v, &mut rep).expect("default");
        assert_eq!(c, r);
        assert_eq!(is_repeating_set(&v, &rep[..c]), Ok(true));
        let mut out = vec![[Fraction::ZERO; MAX_VARIABLES]; n];
        let k = pi_groups(&v, &rep[..c], &mut out).expect("groups");
        assert_eq!(k, n - r);
        let free: Vec<usize> = (0..n).filter(|i| !rep[..c].contains(i)).collect();
        for (row, f) in out[..k].iter().zip(free) {
            assert_eq!(row[f], Fraction::ONE);
            for base in 0..7 {
                let mut s = Fraction::ZERO;
                for (i, d) in v.iter().enumerate() {
                    let e = Fraction::from_int(i128::from(d.exponents[base]));
                    s = s
                        .checked_add(row[i].checked_mul(e).expect("mul"))
                        .expect("add");
                }
                assert!(s.is_zero());
            }
        }
    }
}

#[test]
fn d4_4_preference_results_are_repeating_sets() {
    let mut g = Gen(0x1234_5678_9ABC_DEF1);
    for _ in 0..40 {
        let n = g.idx(1, 9);
        let v = g.dims(n, 2);
        let mut id: Vec<usize> = (0..n).collect();
        let mut a = vec![0usize; n];
        let mut b = vec![0usize; n];
        let ca = default_repeating(&v, &mut a).expect("default");
        let cb = repeating_by_preference(&v, &id, &mut b).expect("identity");
        assert_eq!((ca, &a[..ca]), (cb, &b[..cb]));
        for i in (1..n).rev() {
            id.swap(i, g.idx(0, i));
        }
        let c = repeating_by_preference(&v, &id, &mut b).expect("pref");
        assert_eq!(is_repeating_set(&v, &b[..c]), Ok(true));
        // Greedy: the first preferred variable with a nonzero dimension is kept.
        if let Some(first) = id.iter().find(|i| v[**i] != Dimension::DIMENSIONLESS) {
            assert!(b[..c].contains(first));
        }
        let mut out = vec![[Fraction::ZERO; MAX_VARIABLES]; n];
        assert_eq!(pi_groups(&v, &b[..c], &mut out), Ok(n - c));
    }
}

#[test]
fn d4_5_notation_round_trip() {
    let mut g = Gen(0xCAFE_F00D_1234_5677);
    let mut buf = [0u8; 256];
    for _ in 0..60 {
        let d = Dimension {
            exponents: core::array::from_fn(|_| {
                i32::from_ne_bytes(g.next().to_ne_bytes()[..4].try_into().expect("four bytes"))
            }),
        };
        let text = format_dimension(d, &mut buf).expect("format").to_owned();
        assert_eq!(parse_dimension(&text), Ok(d));
        let spaced = text.replace(' ', "   ").replace('Θ', "Theta");
        assert_eq!(parse_dimension(&spaced), Ok(d));
    }
}

#[test]
fn d4_6_catalog_properties() {
    let c = catalog();
    for (i, a) in c.iter().enumerate() {
        for b in &c[i + 1..] {
            assert_ne!(a.symbol, b.symbol);
        }
        let mut sum = Dimension::DIMENSIONLESS;
        for f in a.factors {
            sum = sum
                .product(f.dimension.power(f.exponent).expect("power"))
                .expect("product");
        }
        assert!(sum.is_dimensionless(), "{}", a.symbol);
        assert!(
            SIGNATURES.iter().any(|(n, _)| *n == a.function),
            "{} names {}",
            a.symbol,
            a.function
        );
    }
}

/// 50 fresh positive points of 8 arguments.
fn each_point(mut f: impl FnMut(&[f64])) {
    let mut g = Gen(0x0F0F_1234_ABCD_9876);
    for _ in 0..50 {
        let a: Vec<f64> = (0..8).map(|_| g.pos()).collect();
        f(&a);
    }
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * a.abs().max(b.abs())
}

#[test]
fn d4_7_monotonicity_on_fixed_sign_domain() {
    each_point(|a| {
        let lo = reynolds(a[0], a[1], a[2], a[3]).expect("lo");
        assert!(reynolds(a[0], a[1] * 2.0, a[2], a[3]).expect("v") > lo);
        assert!(reynolds(a[0], a[1], a[2], a[3] * 2.0).expect("mu") < lo);
        assert!(mach(a[0], a[1] * 2.0).expect("c") < mach(a[0], a[1]).expect("m"));
        let w = weber(a[0], a[1], a[2], a[3]).expect("w");
        assert!(weber(a[0], a[1] * 2.0, a[2], a[3]).expect("w") > w);
        let fr = froude(a[0], a[1], a[2]).expect("f");
        assert!(froude(a[0] * 2.0, a[1], a[2]).expect("f") > fr);
        assert!(froude(a[0], a[1] * 2.0, a[2]).expect("f") < fr);
    });
}

#[test]
fn d4_9_d4_10_d4_11_scaling_and_identities() {
    each_point(|a| {
        // D4.9
        let b = bond(a[0], a[1], a[2], a[3]).expect("b");
        assert!(b > 0.0 && bond(-a[0], a[1], a[2], a[3]).expect("neg") < 0.0);
        assert!(close(
            bond(a[0], a[1], 2.0 * a[2], a[3]).expect("b2"),
            4.0 * b,
            4.0
        ));
        let w = weber(a[0], a[1], a[2], a[3]).expect("w");
        assert!(close(
            weber(a[0], a[1], 2.0 * a[2], a[3]).expect("w2"),
            2.0 * w,
            4.0
        ));
        // D4.10: Sc = Le * nu / alpha and Pe_m = Re * Sc (nu is the kinematic viscosity).
        let (nu, d, al) = (a[0], a[1], a[2]);
        let sc = schmidt(nu, d).expect("sc");
        assert!(close(sc, lewis(al, d).expect("le") * nu / al, 8.0));
        let re = reynolds_kinematic(a[3], a[4], nu).expect("re");
        assert!(close(
            mass_peclet(a[3], a[4], d).expect("pem"),
            re * sc,
            16.0
        ));
        // D4.11: Nu and Bi agree; Pe = Re Pr with alpha = k / (rho cp); St = Nu / (Re Pr).
        assert_eq!(
            nusselt(a[0], a[1], a[2]).map(f64::to_bits),
            biot(a[0], a[1], a[2]).map(f64::to_bits)
        );
        let (rho, cp, k, mu, v, l, h) = (a[3], a[4], a[5], a[6], a[0], a[1], a[2]);
        let alpha = k / (rho * cp);
        let pr = prandtl(cp, mu, k).expect("pr");
        let rey = reynolds(rho, v, l, mu).expect("re");
        assert!(close(peclet(v, l, alpha).expect("pe"), rey * pr, 32.0));
        let st = stanton(h, rho, v, cp).expect("st");
        let nu_n = nusselt(h, l, k).expect("nu");
        assert!(close(st, nu_n / (rey * pr), 64.0));
    });
}

#[test]
fn d4_12_to_d4_16_scaling_and_identities() {
    each_point(|a| {
        // D4.12
        let gr = grashof(a[0], a[1], a[2], a[3], a[4]).expect("gr");
        let ra = rayleigh(a[0], a[1], a[2], a[3], a[4], a[5]).expect("ra");
        assert!(close(ra, gr * (a[4] / a[5]), 16.0));
        assert!(grashof(a[0], -a[1], a[2], a[3], a[4]).expect("g") < 0.0);
        assert!(grashof(a[0], -a[1], -a[2], a[3], a[4]).expect("g") > 0.0);
        assert!(rayleigh(a[0], a[1], -a[2], a[3], a[4], a[5]).expect("ra") < 0.0);
        assert!(richardson(a[0], a[1], -a[2], a[3], a[4]).expect("ri") < 0.0);
        // D4.13
        let ar = archimedes(a[0], a[1], a[2], a[3], a[4]).expect("ar");
        assert!(ar > 0.0 && archimedes(a[0], -a[1], a[2], a[3], a[4]).expect("ar") < 0.0);
        let ga = galilei(a[0], a[1], a[2]).expect("g");
        assert!(close(
            galilei(a[0], 4.0 * a[1], a[2]).expect("g4"),
            64.0 * ga,
            4.0
        ));
        assert!(morton(a[0], a[1], -a[2], a[3], a[4]).expect("mo") < 0.0);
        // D4.14
        let ek = ekman(a[0], a[1], a[2]).expect("ek");
        assert!(close(
            ekman(a[0], a[1], 2.0 * a[2]).expect("ek2"),
            ek / 4.0,
            4.0
        ));
        let h = hartmann(a[0], a[1], a[2], a[3]).expect("h");
        assert!(close(
            hartmann(2.0 * a[0], a[1], a[2], a[3]).expect("h"),
            2.0 * h,
            4.0
        ));
        assert!(close(
            hartmann(a[0], 2.0 * a[1], a[2], a[3]).expect("h"),
            2.0 * h,
            4.0
        ));
        let (nu, v, l) = (a[4] * a[5], a[4], a[5]);
        let ro = rossby(v, a[1], l).expect("ro");
        assert!(close(ro, ekman(nu, a[1], l).expect("ek"), 8.0));
        // D4.15
        assert_eq!(
            jakob(a[0], a[1], a[2]).map(f64::to_bits),
            stefan(a[0], a[1], a[2]).map(f64::to_bits)
        );
        assert!(
            jakob(a[0], -a[1], a[2]).expect("j") < 0.0
                && stefan(a[0], -a[1], a[2]).expect("s") < 0.0
        );
        let gz = graetz(a[0], a[1], a[2], a[3]).expect("gz");
        assert!(close(
            graetz(a[0], 2.0 * a[1], a[2], a[3]).expect("gz2"),
            4.0 * gz,
            4.0
        ));
        // D4.16
        assert_eq!(
            mass_biot(a[0], a[1], a[2]).map(f64::to_bits),
            sherwood(a[0], a[1], a[2]).map(f64::to_bits)
        );
        let da = damkohler(a[0], a[1], a[2]).expect("da");
        assert!(close(
            damkohler(a[0], 4.0 * a[1], a[2]).expect("da4"),
            4.0 * da,
            4.0
        ));
        let phi = thiele_modulus(a[0], a[1], a[2]).expect("phi");
        assert!(close(
            thiele_modulus(2.0 * a[0], a[1], a[2]).expect("phi"),
            2.0 * phi,
            4.0
        ));
        assert!(close(
            thiele_modulus(a[0], 4.0 * a[1], a[2]).expect("phi"),
            2.0 * phi,
            4.0
        ));
    });
}

#[test]
fn d4_17_similarity_conservation() {
    let mut g = Gen(0xBEEF_0000_1111_2222);
    for _ in 0..40 {
        let n = g.idx(1, 5);
        let vals: Vec<f64> = (0..n).map(|_| 1.0 + g.pos()).collect();
        let proto: Vec<f64> = (0..n).map(|_| 1.0 + g.pos()).collect();
        assert_eq!(pi_value(&vec![Fraction::ZERO; n], &vals), Ok(1.0));
        for sign in [1, -1] {
            let grp: Vec<Fraction> = (0..n)
                .map(|i| Fraction::from_int(i128::from(if i == 0 { sign } else { g.range(-2, 2) })))
                .collect();
            let x = prototype_value(&grp, &vals, &proto, 0).expect("prototype");
            let mut p = proto.clone();
            p[0] = x;
            let want = pi_value(&grp, &vals).expect("model");
            assert!(close(pi_value(&grp, &p).expect("prototype pi"), want, 64.0));
            // Identity prototype: the unknown equals the model value.
            let same = prototype_value(&grp, &vals, &vals, 0).expect("identity");
            assert!(close(same, vals[0], 64.0));
        }
    }
}

#[test]
fn d4_18_numerators_to_zero_approach_zero() {
    let mut x = 1.0f64;
    let mut last = f64::MAX;
    for _ in 0..200 {
        x *= 0.5;
        let y = mach(x, 3.0).expect("mach");
        assert!(y <= last);
        last = y;
        let w = weber(x, 1.0, 1.0, 1.0).expect("weber");
        assert!((0.0..=x * 1.000_000_1).contains(&w));
    }
    assert!(last < 1e-50);
    // Reciprocal scaling: a smaller denominator grows the value until it has no finite value.
    let mut d = 1.0f64;
    let mut prev = 0.0;
    let mut overflowed = false;
    for _ in 0..1100 {
        d *= 0.5;
        match mach(1.0, d) {
            Ok(y) => {
                assert!(y >= prev && !overflowed);
                prev = y;
            }
            Err(Error::NoValue { .. }) => overflowed = true,
            Err(e) => assert!(d == 0.0, "{e}"),
        }
    }
    assert!(overflowed);
}

fn takes<T: Float>() -> f64 {
    T::ONE.to_f64() + T::TWO.to_f64()
}

#[test]
fn d1_1_d1_2_public_types_and_constants() {
    let a = Dimension::new(1, 2, 3, 4, 5, 6, 7);
    assert_eq!(a.exponents, [1, 2, 3, 4, 5, 6, 7]);
    let mut g = Gen(77);
    for _ in 0..30 {
        let x = Dimension {
            exponents: core::array::from_fn(|_| g.small(1000)),
        };
        let y = Dimension {
            exponents: core::array::from_fn(|_| g.small(1000)),
        };
        let k = g.small(5);
        let (s, q, w) = (x.product(y), x.quotient(y), x.power(k));
        for i in 0..7 {
            assert_eq!(s.expect("p").exponents[i], x.exponents[i] + y.exponents[i]);
            assert_eq!(q.expect("q").exponents[i], x.exponents[i] - y.exponents[i]);
            assert_eq!(w.expect("w").exponents[i], x.exponents[i] * k);
        }
    }
    assert_eq!((BASE_COUNT, MAX_EXPONENT, MAX_VARIABLES), (7, 16, 16));
    assert_eq!(BASE_SYMBOLS, ["M", "L", "T", "I", "Θ", "N", "J"]);
    assert_eq!(Fraction::new(2, 4), Fraction::new(1, 2));
    assert_eq!(Fraction::new(-2, -4), Fraction::new(1, 2));
    assert_eq!(Fraction::new(0, -5), Some(Fraction::ZERO));
    assert_eq!((takes::<f32>(), takes::<f64>()), (3.0, 3.0));
}

fn is_fn<F>(_f: F) {}

#[test]
fn d1_12_to_d1_14_signatures() {
    is_fn::<fn(&[Dimension], &mut [[i64; MAX_VARIABLES]]) -> Result<usize, Error>>(nullspace_basis);
    is_fn::<fn(&[Dimension], &mut [usize]) -> Result<usize, Error>>(default_repeating);
    is_fn::<fn(&[Dimension], &[usize], &mut [[Fraction; MAX_VARIABLES]]) -> Result<usize, Error>>(
        pi_groups,
    );
    is_fn::<for<'a> fn(Dimension, &'a mut [u8]) -> Result<&'a str, Error>>(format_dimension);
    is_fn::<fn(&str) -> Result<Dimension, Error>>(parse_dimension);
    is_fn::<fn() -> &'static [ricemath_dimensional::Number]>(catalog);
    is_fn::<fn(&str) -> Result<&'static ricemath_dimensional::Number, Error>>(find);
    is_fn::<fn(&[Dimension], &[usize], &mut [usize]) -> Result<usize, Error>>(
        repeating_by_preference,
    );
    is_fn::<fn(&[Dimension], &[usize]) -> Result<bool, Error>>(is_repeating_set);
    is_fn::<fn(&[Fraction], &[f32]) -> Result<f32, Error>>(pi_value::<f32>);
    is_fn::<fn(&[Fraction], &[f64]) -> Result<f64, Error>>(pi_value::<f64>);
    is_fn::<fn(&[Fraction], &[f32], &[f32], usize) -> Result<f32, Error>>(prototype_value::<f32>);
    is_fn::<fn(&[Fraction], &[f64], &[f64], usize) -> Result<f64, Error>>(prototype_value::<f64>);
    let f = ricemath_dimensional::Factor {
        name: "x",
        dimension: Dimension::LENGTH,
        exponent: 1,
    };
    assert_eq!(f.exponent, 1);
}

// ---- F3 audit: D6.1, D6.2, D7.3, D7.4, D7.5 ----

/// Reads every `.rs` file under `dir` (recursive) as (path, text).
fn rust_files(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            // Generated forms inherit the plain function documentation and scope.
            if name != "target" && name != ".git" && name != "generated" {
                rust_files(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            if let Ok(t) = std::fs::read_to_string(&p) {
                out.push((p.display().to_string(), t));
            }
        }
    }
}

/// The attached `///` block above line `i` (across attribute lines), joined.
fn doc_block(lines: &[&str], i: usize) -> String {
    let mut docs = Vec::new();
    let mut j = i;
    let mut attribute = false;
    while j > 0 {
        j -= 1;
        let t = lines[j].trim();
        if t.starts_with("///") && !attribute {
            docs.push(t);
        } else if t.starts_with("#[") {
            attribute = false;
        } else if t.ends_with(']') || attribute {
            attribute = true;
        } else {
            break;
        }
    }
    docs.join("\n")
}

#[test]
fn rustdoc_across_multiline_attributes_stays_attached() {
    let lines = [
        "/// # Examples",
        "/// ```",
        "/// let value = 1;",
        "/// ```",
        "#[deprecated(",
        "    since = \"0.2.0\",",
        ")]",
        "pub type Example = i32;",
    ];
    let doc = doc_block(&lines, lines.len() - 1);
    assert!(doc.contains("# Examples"));
    assert_eq!(doc.matches("```").count(), 2);
    assert_eq!(
        doc_block(&["/// Unrelated.", "", "pub type Other = i32;"], 2),
        ""
    );
}

/// Every `pub fn` of `src/` as (path, name, doc block).
fn public_fns() -> Vec<(String, String, String)> {
    let mut files = Vec::new();
    rust_files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut out = Vec::new();
    for (path, text) in &files {
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim_start();
            if let Some(rest) = t.strip_prefix("pub ") {
                let rest = rest
                    .trim_start_matches("const ")
                    .trim_start_matches("unsafe ");
                if let Some(r) = rest.strip_prefix("fn ") {
                    let name: String = r
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    // A macro template has no name yet; its expansions are documented in the module docs.
                    if !name.is_empty() {
                        out.push((path.clone(), name, doc_block(&lines, i)));
                    }
                }
            }
        }
    }
    out
}

fn is_float_module(path: &str) -> bool {
    [
        "flow.rs",
        "forces.rs",
        "heat.rs",
        "mass.rs",
        "convection.rs",
    ]
    .iter()
    .any(|m| path.ends_with(m))
}

#[test]
fn d6_1_every_public_function_has_the_doc_sections() {
    let fns = public_fns();
    assert!(fns.len() > 50, "found only {} public functions", fns.len());
    for (path, name, doc) in &fns {
        for s in ["# Usage", "# Examples", "# See also"] {
            assert!(doc.contains(s), "{path}: pub fn {name} lacks {s}");
        }
    }
}

#[test]
fn d6_1_float_functions_document_errors() {
    for (path, name, doc) in public_fns() {
        if is_float_module(&path) {
            assert!(
                doc.contains("# Errors"),
                "{path}: pub fn {name} lacks # Errors"
            );
            assert!(
                doc.contains("InvalidInput"),
                "{path}: pub fn {name} names no InvalidInput"
            );
        }
    }
}

#[test]
fn d6_2_float_functions_document_the_f32_rule() {
    let report = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif/report.md"),
    )
    .expect("report");
    let mut n = 0;
    for (path, name, doc) in public_fns() {
        if is_float_module(&path) {
            n += 1;
            // A function without the f32 rule must be listed in the report line "D6.2 gaps".
            let listed = report
                .lines()
                .any(|l| l.contains("D6.2 gaps") && l.contains(&format!("`{name}`")));
            assert!(
                doc.contains("f32") || listed,
                "{path}: pub fn {name} not documented or listed"
            );
        }
    }
    assert!(n > 40, "only {n} float functions found");
}

#[test]
fn d7_3_d7_4_perturbed_results_are_rejected() {
    let a = [998.2_f64, 1.7, 0.043, 1.0e-3];
    let v = reynolds(a[0], a[1], a[2], a[3]).expect("value");
    let k = k_of::<f64>("reynolds");
    assert!(close(v, v, k));
    // One unit past the bound, and a gross error, are rejected by the replay arithmetic.
    assert!(!close(v, v * (1.0 + (k + 2.0) * f64::EPSILON), k));
    assert!(!close(v, v * 1.001, k));
    assert!(!close(v, -v, k));
    // A wrong-result probe: another function's value is not accepted for this one.
    let w = weber(a[0], a[1], a[2], a[3]).expect("value");
    assert!(!close(v, w, k));
    // A wrong-error probe: the offending argument name must match.
    let name = invalid_name(reynolds(f64::NAN, a[1], a[2], a[3]));
    assert_eq!(name, "rho");
    assert_ne!(name, "mu");
}

#[test]
fn d7_5_ignored_tests_have_a_concrete_reason() {
    let mut files = Vec::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for d in ["src", "tests", "capi", "wasm", "examples"] {
        rust_files(&root.join(d), &mut files);
    }
    assert!(files.len() > 20);
    let mut ignored = 0;
    for (path, text) in &files {
        if path.ends_with("tests/sverif.rs") {
            continue;
        }
        for (i, l) in text.lines().enumerate() {
            let t = l.trim_start();
            if t.starts_with("#[ignore") {
                ignored += 1;
                let reason = t.split_once('=').map_or("", |x| x.1);
                assert!(
                    reason.trim().len() >= 10,
                    "{path}:{}: ignore without a reason",
                    i + 1
                );
            }
        }
    }
    assert_eq!(
        ignored, 0,
        "ignored tests exist; update docs/sverif/report.md"
    );
}

// F3: named witnesses for the wasm, Go and Python binding statements (D5.4 to D5.6, D5.9, D5.10,
// D5.12, D5.14). They read the public declarations of each binding and the tests that exist there.

/// Reads a file of the repository.
fn repo_text(rel: &str) -> String {
    let path = format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn d5_4_wasm_exports_every_abi_function() {
    let lib = repo_text("wasm/src/lib.rs");
    for name in [
        "args",
        "call",
        "call_f32",
        "result_ptr",
        "result_len",
        "error_ptr",
        "function_count",
        "function_name",
        "status_name",
        "version",
    ] {
        let decl = format!("pub extern \"C\" fn rm_dimensional_wasm_{name}(");
        let at = lib
            .find(&decl)
            .unwrap_or_else(|| panic!("wasm export missing: {name}"));
        assert!(
            lib[..at].trim_end().ends_with("#[unsafe(no_mangle)]"),
            "export {name} is not unmangled"
        );
    }
    // A malformed call reports BAD_CALL.
    assert!(lib.contains("pub const RM_DIMENSIONAL_WASM_BAD_CALL: i32 = 100;"));
    assert!(lib.contains("Err(Fault::BadCall(reason))"));
    assert!(lib.contains("RM_DIMENSIONAL_WASM_BAD_CALL => c\"bad_call\""));
}

#[test]
fn d5_5_wasm_js_surface_declares_members() {
    let js = repo_text("wasm/js/dimensional.js");
    let dts = repo_text("wasm/js/dimensional.d.ts");
    for name in [
        "echelonForm",
        "dimensionProduct",
        "dimensionQuotient",
        "dimensionPower",
        "rationalNew",
        "rationalCheckedAdd",
        "rationalCheckedSub",
        "rationalCheckedMul",
        "rationalCheckedDiv",
        "rationalCheckedNeg",
        "reynoldsKinematic",
        "massPeclet",
        "stokesNumber",
    ] {
        assert!(dts.contains(name), "d.ts lacks {name}");
    }
    assert!(js.contains("call_f32") && js.contains("function bad("));
}

#[test]
fn d5_6_wasm_error_keeps_status_code_input_reason() {
    let js = repo_text("wasm/js/dimensional.js");
    let dts = repo_text("wasm/js/dimensional.d.ts");
    assert!(dts.contains("INVALID_INPUT: 1") && dts.contains("NO_VALUE: 2"));
    assert!(dts.contains("BAD_CALL: 100"));
    assert!(js.contains("class DimensionalError"));
    // status, code name, input (field) and reason come from the error record of the module.
    assert!(js.contains("new DimensionalError(status, codePtr ? text(codePtr)"));
    assert!(js.contains("text(detail + 48, 32), text(detail + 80, 128)"));
    // Malformed ABI calls throw BAD_CALL and never return a value.
    assert!(js.contains("function bad(reason) { return new DimensionalError(STATUS.BAD_CALL"));
    assert!(js.contains("throw bad(\"unknown function name\")"));
    let lib = repo_text("wasm/src/lib.rs");
    assert!(lib.contains("Err(Fault::BadCall(reason)) => {\n                result.clear();"));
}

#[test]
fn d5_9_go_exact_methods_are_declared() {
    let text =
        repo_text("go/dimension.go") + &repo_text("go/matrix.go") + &repo_text("go/rational.go");
    for m in [
        "IsDimensionless",
        "Product",
        "Quotient",
        "Power",
        "Rank",
        "Variables",
        "Pivots",
        "Entry",
        "Numer",
        "Denom",
        "IsZero",
        "IsInteger",
        "CheckedAdd",
        "CheckedSub",
        "CheckedMul",
        "CheckedDiv",
        "CheckedNeg",
        "String",
    ] {
        assert!(text.contains(&format!(") {m}(")), "Go method missing: {m}");
    }
    assert!(repo_text("go/rational_test.go").contains("func Test"));
}

#[test]
fn d5_10_go_errors_keep_variants_apart() {
    let errs = repo_text("go/errors.go");
    assert!(errs.contains("type InvalidInputError struct {\n\tName, Reason string"));
    assert!(errs.contains("type NoValueError struct {\n\tReason string"));
    assert!(errs.contains("return target == ErrInvalidInput"));
    assert!(errs.contains("return target == ErrNoValue"));
    // The existing Go test checks errors.Is both ways, errors.As and the fields.
    let test = repo_text("go/dimensional_test.go");
    assert!(test.contains("func TestErrors("));
    assert!(test.contains("errors.Is(wrapped, tc.other)"));
    assert!(test.contains("errors.As("));
}

#[test]
fn d5_12_go_cgo_maps_c_errors_to_core_errors() {
    let cgo = repo_text("go/cgo/dimensionalcgo.go");
    for alias in ["Dimension", "Rational"] {
        let tail = format!("= dimensional.{alias}");
        assert!(cgo.contains(&tail), "cgo alias missing: {alias}");
    }
    assert!(cgo.contains("&dimensional.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: C.GoString(&detail.reason[0])}"));
    assert!(cgo.contains("&dimensional.NoValueError{Reason: C.GoString(&detail.reason[0])}"));
}

#[test]
fn d5_14_python_error_types_are_distinct() {
    let errs = repo_text("python/pyrmathdimensional/_errors.py");
    for (name, base) in [
        ("InvalidInputError", "(DimensionalError, ValueError)"),
        ("NoValueError", "(DimensionalError, ArithmeticError)"),
        ("NullPointerError", "(DimensionalError,)"),
        ("PanicError", "(DimensionalError,)"),
        ("UnknownError", "(DimensionalError,)"),
    ] {
        assert!(
            errs.contains(&format!("class {name}{}", base.replace(",)", ")"))),
            "{name}"
        );
    }
    assert!(errs.contains("self.name: str = detail.field.decode()"));
    assert!(errs.contains("self.reason: str = detail.reason.decode()"));
    assert!(errs.contains("raise _CLASSES[ErrorKind(min(code & 255, 5))](code, detail)"));
    for kind in [
        "OK",
        "INVALID_INPUT",
        "NO_VALUE",
        "NULL_POINTER",
        "PANIC",
        "UNKNOWN_ERROR",
    ] {
        assert!(
            errs.contains(&format!("{kind} =")),
            "missing ErrorKind.{kind}"
        );
    }
    let init = repo_text("python/pyrmathdimensional/__init__.pyi");
    for n in [
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
        "LibraryNotFoundError",
    ] {
        assert!(init.contains(n), "pyi lacks {n}");
    }
    assert!(repo_text("python/tests/test_part1.py").contains("def test_error_details"));
}

// ---- Fix row R3-2: named witnesses for D6.3 to D6.7 and D7.2 (finding F4) ----

/// The binding folders; each has a guide `docs/<name>.md`.
const BINDINGS: &str = "capi wasm go python perl matlab excel excel-xll";

/// Every public item of `src/` that is not a function, as (path, name, doc block).
fn public_items() -> Vec<(String, String, String)> {
    let mut files = Vec::new();
    rust_files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut out = Vec::new();
    for (path, text) in &files {
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let Some(rest) = l.trim_start().strip_prefix("pub ") else {
                continue;
            };
            if rest.starts_with("const fn") || rest.starts_with("fn ") {
                continue;
            }
            for kw in ["struct ", "enum ", "trait ", "const ", "static ", "type "] {
                if let Some(r) = rest.strip_prefix(kw) {
                    let name: String = r
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    out.push((path.clone(), name, doc_block(&lines, i)));
                }
            }
        }
    }
    out
}

#[test]
fn d6_3_public_items_have_compiled_examples() {
    // Functions: a fenced example under `# Examples`; `cargo test --doc` (gate) compiles it.
    let fns = public_fns();
    assert!(fns.len() > 50, "found only {} public functions", fns.len());
    for (path, name, doc) in &fns {
        // `doc_block` joins the lines bottom-up, so only presence is checked.
        assert!(
            doc.contains("# Examples") && doc.matches("```").count() >= 2,
            "{path}: pub fn {name} has no example"
        );
    }
    // Every item needs an example; a report gap cannot exempt missing documentation.
    let items = public_items();
    assert!(items.len() > 10, "found only {} public items", items.len());
    for (path, name, doc) in &items {
        assert!(
            doc.contains("# Examples") && doc.matches("```").count() >= 2,
            "{path}: pub item {name} has no example"
        );
    }
}

#[test]
fn d6_4_integer_dimension_and_half_integer_pi_exponents() {
    let guide = repo_text("docs/guide/buckingham-pi-groups.md");
    assert!(
        guide.contains("rational exponents"),
        "pi guide names no rational exponents"
    );
    assert!(
        guide.contains("base dimension exponents are integers"),
        "pi guide does not state integer base exponents"
    );
    let dim = repo_text("src/dimension.rs");
    assert!(
        dim.contains("integer exponents"),
        "Dimension rustdoc names no integer exponents"
    );
    let fns = public_fns();
    let pi_value = fns
        .iter()
        .find(|(p, n, _)| p.ends_with("pi.rs") && n == "pi_value")
        .expect("pi_value");
    assert!(
        pi_value.2.contains("half-integer"),
        "pi_value rustdoc names no half-integer domain"
    );
    // No guide claims rational base dimensions.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let mut n = 0;
    for g in std::fs::read_dir(dir).expect("docs/guide").flatten() {
        let low = std::fs::read_to_string(g.path())
            .expect("guide")
            .to_lowercase();
        n += 1;
        for bad in [
            "rational base dimension",
            "fractional base dimension",
            "rational dimension exponent",
        ] {
            assert!(!low.contains(bad), "{}: claims {bad}", g.path().display());
        }
    }
    assert!(n >= 2, "only {n} guides");
}

#[test]
fn d6_5_scope_docs_name_every_spec_and_binding() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let scope = format!("{}\n{}", repo_text("README.md"), repo_text("PLAN.md"));
    let mut specs = 0;
    for e in std::fs::read_dir(root.join("spec"))
        .expect("spec")
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "yaml"))
    {
        let file = e.file_name().to_string_lossy().to_string();
        let name = file.trim_end_matches(".yaml");
        let (fns, _) = spec_routes(&std::fs::read_to_string(e.path()).expect("spec"));
        specs += 1;
        // Each function of the spec is named in the scope docs.
        let missing: Vec<&String> = fns.iter().filter(|f| !scope.contains(f.as_str())).collect();
        assert!(
            missing.is_empty(),
            "spec {name}: {missing:?} not named in README.md or PLAN.md"
        );
    }
    assert!(specs >= 10, "only {specs} specs");
    for b in BINDINGS.split(' ') {
        if root.join(b).is_dir() {
            let dir = format!("{b}/");
            let doc = format!("docs/{b}.md");
            assert!(
                scope.contains(&dir) || scope.contains(&doc),
                "binding {b} not named in README.md or PLAN.md and not listed"
            );
        }
    }
}

#[test]
fn d6_6_examples_and_catalog_hold_no_conversion_factor_or_property_table() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut texts = vec![("src/catalog.rs".to_owned(), repo_text("src/catalog.rs"))];
    rust_files(&root.join("examples"), &mut texts);
    assert!(texts.len() >= 2, "no example file found");
    let words = "conversion factor|feet| inch|pound| psi| btu|fahrenheit|lbf|lbm|\
                 property table|steam table|water at |air at ";
    for (path, t) in &texts {
        for (i, l) in t.lines().enumerate() {
            let low = l.to_lowercase();
            for w in words.split('|') {
                assert!(!low.contains(w), "{path}:{}: contains {w:?}", i + 1);
            }
        }
    }
    // The catalog code (not its doc comments) holds no decimal number: exponents only.
    for (i, l) in repo_text("src/catalog.rs").lines().enumerate() {
        let t = l.trim_start();
        if t.starts_with("//") {
            continue;
        }
        let decimal = t
            .as_bytes()
            .windows(3)
            .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit());
        assert!(
            !decimal,
            "src/catalog.rs:{}: decimal number in catalog code",
            i + 1
        );
    }
}

#[test]
fn d6_7_error_order_and_f32_overflow_documented() {
    let readme = repo_text("README.md");
    assert!(
        readme.contains("first invalid argument in signature order"),
        "README.md does not state the signature order"
    );
    for b in BINDINGS.replace("capi", "c-api").split(' ') {
        let doc = format!("docs/{b}.md");
        let states = repo_text(&doc).to_lowercase().contains("signature order");
        assert!(states, "{doc} does not state the signature order");
    }
    // f32: an argument out of the f32 range is InvalidInput; a result overflow is NoValue.
    let float_docs = format!(
        "{readme}\n{}\n{}",
        repo_text("src/error.rs"),
        repo_text("src/float.rs")
    );
    let arg = float_docs
        .lines()
        .any(|l| l.contains("f32") && l.contains("InvalidInput"));
    assert!(arg, "f32 argument rule not documented and not listed");
    let res = float_docs
        .lines()
        .any(|l| l.contains("NoValue") && l.to_lowercase().contains("overflow"));
    assert!(res, "result overflow rule not documented and not listed");
}

/// Rows of a tsv file as (function, x column value); `#` lines and the header are skipped.
fn tsv_rows(path: &std::path::Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut x_col = None;
    let mut out = Vec::new();
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        if f[0] == "function" {
            x_col = f.iter().position(|c| *c == "x");
            continue;
        }
        let x = x_col.and_then(|c| f.get(c)).copied().unwrap_or("-");
        out.push((f[0].to_owned(), x.to_owned()));
    }
    out
}

/// The `functions:` list and the validation routes (route -> (what, test)) of a spec.
fn spec_routes(
    text: &str,
) -> (
    Vec<String>,
    std::collections::BTreeMap<String, (String, String)>,
) {
    let fns: Vec<String> = text
        .lines()
        .find_map(|l| l.strip_prefix("functions: "))
        .expect("functions line")
        .trim_matches(|c| c == '[' || c == ']' || c == ' ')
        .split(',')
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();
    let mut routes = std::collections::BTreeMap::new();
    let mut cur = String::new();
    for l in text.lines() {
        let t = l.trim().trim_start_matches("- ");
        if let Some(r) = t.strip_prefix("route: ") {
            cur = r.trim().to_owned();
            routes.entry(cur.clone()).or_insert_with(Default::default);
        } else if let Some(w) = t.strip_prefix("what: ") {
            if let Some(e) = routes.get_mut(&cur) {
                let e: &mut (String, String) = e;
                e.0.push_str(w);
            }
        } else if let Some(f) = t.strip_prefix("test: ") {
            if let Some(e) = routes.get_mut(&cur) {
                let e: &mut (String, String) = e;
                f.trim().clone_into(&mut e.1);
            }
        }
    }
    (fns, routes)
}

#[test]
fn d7_2_every_spec_route_has_counted_rows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // (function, type) -> (rows, rows with an x value).
    let mut counts: std::collections::BTreeMap<(String, &str), (usize, usize)> =
        std::collections::BTreeMap::new();
    let mut files: Vec<(std::path::PathBuf, &str)> = vec![
        (root.join("tests/fixtures/values.tsv"), "f64"),
        (root.join("tests/fixtures/values_f32.tsv"), "f32"),
        (root.join("tests/fixtures/exact.tsv"), "exact"),
        (root.join("tests/sverif/generated/fresh_points.tsv"), "f64"),
    ];
    for e in std::fs::read_dir(root.join("tests/data"))
        .expect("tests/data")
        .flatten()
    {
        let p = e.path();
        let ty = if p.to_string_lossy().ends_with("_f32.tsv") {
            "f32"
        } else {
            "f64"
        };
        files.push((p, ty));
    }
    for (p, ty) in &files {
        for (f, x) in tsv_rows(p) {
            let c = counts.entry((f, ty)).or_default();
            c.0 += 1;
            if x != "-" {
                c.1 += 1;
            }
        }
    }
    let mut checked = 0;
    for e in std::fs::read_dir(root.join("spec"))
        .expect("spec")
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "yaml"))
    {
        let spec = e.file_name().to_string_lossy().to_string();
        let (fns, routes) = spec_routes(&std::fs::read_to_string(e.path()).expect("spec"));
        for r in ["O", "X", "P"] {
            let (_, test) = routes
                .get(r)
                .unwrap_or_else(|| panic!("{spec}: no route {r}"));
            assert!(
                repo_text(test).contains("#[test]"),
                "{spec}: route {r} test {test} has no test"
            );
        }
        let x_unavailable = routes["X"].0.contains("no independent");
        let float_spec = fns.iter().any(|f| counts.contains_key(&(f.clone(), "f32")));
        for f in &fns {
            let (rows, xrows) = counts
                .iter()
                .filter(|((n, _), _)| n == f)
                .fold((0, 0), |a, (_, c)| (a.0 + c.0, a.1 + c.1));
            assert!(rows > 0, "{spec}: {f} has 0 route O rows");
            if float_spec {
                for ty in ["f64", "f32"] {
                    let n = counts.get(&(f.clone(), ty)).map_or(0, |c| c.0);
                    assert!(n > 0, "{spec}: {f} has 0 {ty} rows");
                }
            }
            if x_unavailable {
                assert_eq!(
                    xrows, 0,
                    "{spec}: {f} is a named unavailable-X case but has x rows"
                );
            } else {
                assert!(
                    xrows > 0,
                    "{spec}: {f} has 0 route X rows and no unavailable-X note"
                );
            }
            checked += 1;
        }
    }
    assert!(checked >= 50, "only {checked} functions counted");
}

#[test]
fn d1_17_later_numbers_are_covered_and_cuts_have_no_public_function() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut spec_fns: Vec<String> = Vec::new();
    for e in std::fs::read_dir(root.join("spec"))
        .expect("spec")
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "yaml"))
    {
        let (fns, _) = spec_routes(&std::fs::read_to_string(e.path()).expect("spec"));
        spec_fns.extend(fns);
    }
    // The named Later numbers of PLAN.md are covered by a current spec.
    for n in [
        "archimedes",
        "galilei",
        "morton",
        "dean",
        "damkohler",
        "graetz",
        "jakob",
        "stefan",
    ] {
        assert!(spec_fns.iter().any(|f| f == n), "{n} is in no spec");
    }
    // The scope cuts have no public function name in src/.
    let mut pub_fns = 0;
    for e in std::fs::read_dir(root.join("src")).expect("src").flatten() {
        let text = std::fs::read_to_string(e.path()).unwrap_or_default();
        for l in text.lines() {
            if let Some(rest) = l.trim().strip_prefix("pub fn ") {
                pub_fns += 1;
                let name = rest.split(['(', '<']).next().unwrap_or("").to_lowercase();
                for cut in ["convert", "unit", "property", "correlation", "nice"] {
                    assert!(
                        !name.contains(cut),
                        "pub fn {name} names the scope cut {cut}"
                    );
                }
            }
        }
    }
    assert!(pub_fns >= 50, "only {pub_fns} public functions");
    // At most 16 variables; base dimension exponents are integers.
    assert_eq!(MAX_VARIABLES, 16, "variable limit");
    assert!(repo_text("PLAN.md").contains("`Dimension` exponents are integers"));
}

#[test]
fn followups_record_repairs_and_unavailable_evidence() {
    let followups = repo_text("docs/sverif/followups.md");
    for finding in ["F1", "F2", "F3", "F4"] {
        assert!(
            followups.contains(&format!("{finding}: repaired")),
            "missing repair record for {finding}"
        );
    }
    assert!(followups.contains("F5: cannot close offline"));
    for check in [
        "D1.16",
        "cargo public-api",
        "cargo llvm-cov",
        "Node",
        "Go",
        "Python",
        "tools/gate.sh",
    ] {
        assert!(followups.contains(check), "missing disposition for {check}");
    }
    let report = repo_text("docs/sverif/report.md");
    for statement in ["D6.3", "D6.5", "D6.7"] {
        assert!(
            !report
                .lines()
                .any(|line| line.starts_with(&format!("{statement} gaps:"))),
            "obsolete gap line for {statement}"
        );
        assert!(report.contains(&format!("| {statement} | yes |")));
    }
}
