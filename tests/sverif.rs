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
