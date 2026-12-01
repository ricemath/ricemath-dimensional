//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the monotonic runs of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use common::Out;
use ricemath_dimensional::flow::reynolds;
use ricemath_dimensional::matrix::rank;
use ricemath_dimensional::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("reynolds", |a, _| {
        reynolds(a[0], a[1], a[2], a[3]).map(|v| Out::Value(v * (1.0 + 1e-12)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("reynolds", |a, _| {
        reynolds(a[0], a[1], a[2], a[3]).map(|v| Out::Value(v * (1.0 + 1e-5)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("reynolds", |a, _| Ok(Out::Value(a[0] * a[1] * a[2] / a[3])));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("reynolds", |a, _| {
        reynolds(a[0], a[1], a[2], a[3])
            .map(Out::Value)
            .map_err(|e| match e {
                Error::InvalidInput { .. } => Error::InvalidInput {
                    name: "x",
                    reason: "test",
                },
                other => other,
            })
    });
}

/// The plain product `rho * v * l / mu` overflows or underflows `f32` for large or small
/// factors while the value is moderate: the fixture rows reject it (`PLAN.md`, hard cases).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_product_in_f32() {
    common::replay::<f32, _>("reynolds", |a, _| {
        reynolds(a[0], a[1], a[2], a[3]).map(|_| Out::Value(a[0] * a[1] * a[2] / a[3]))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_exact_value() {
    common::replay::<f64, _>("rank", |_, s| {
        rank(&common::variables(s).0).map(|r| Out::Text((r + 1).to_string()))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_float_result_for_an_exact_function() {
    common::replay::<f64, _>("rank", |_, s| {
        rank(&common::variables(s).0).map(|_| Out::Value(1.0))
    });
}

/// The oracle of the fixture files: the value or the error of each row, by the function and
/// the argument text.
struct Oracle {
    map: HashMap<(String, String), Result<Answer, String>>,
}

#[derive(Clone, Debug)]
enum Answer {
    Float(f64),
    Text(String),
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let mut map = HashMap::new();
        for r in common::rows::<T>() {
            let v = r.error.clone().map_or(Ok(Answer::Float(r.o)), Err);
            map.insert((r.function, r.text), v);
        }
        for r in common::exact_rows() {
            let v = r.error.clone().map_or(Ok(Answer::Text(r.value)), Err);
            map.insert((r.function, r.text), v);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, s: &str) -> Result<Out<T>, Error> {
        match self.map.get(&(function.to_string(), s.to_string())) {
            Some(Ok(Answer::Float(o))) => Ok(Out::Value(T::from_f64(*o))),
            Some(Ok(Answer::Text(t))) => Ok(Out::Text(t.clone())),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{function}: no row for {s:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 28] = [
    "alpha",
    "beta",
    "buf",
    "c",
    "cp",
    "d",
    "dp",
    "drho",
    "dt",
    "exponents",
    "f",
    "g",
    "h",
    "hm",
    "k",
    "l",
    "lambda",
    "mu",
    "nu",
    "out",
    "repeating",
    "rho",
    "sigma",
    "symbol",
    "t",
    "text",
    "v",
    "vars",
];

fn helper_accepts_the_oracle<T: Float>(functions: &[String]) -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut total = (0, 0, 0);
    for function in functions {
        let (rows, errors, x) =
            common::replay::<T, _>(function, |_, s| oracle.get(function, s)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    total
}

fn names(rows: Vec<common::Row>) -> Vec<String> {
    let mut v: Vec<String> = rows.into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn helper_accepts_the_f64_oracle() {
    let f = names(common::rows::<f64>());
    assert_eq!(f.len(), 24);
    assert_eq!(helper_accepts_the_oracle::<f64>(&f), (660, 311, 315));
}

#[test]
fn helper_accepts_the_f32_oracle() {
    let f = names(common::rows::<f32>());
    assert_eq!(helper_accepts_the_oracle::<f32>(&f), (660, 311, 329));
}

#[test]
fn helper_accepts_the_exact_oracle() {
    let f = names(common::exact_rows());
    assert_eq!(f.len(), 9);
    assert_eq!(helper_accepts_the_oracle::<f64>(&f), (501, 194, 196));
}
