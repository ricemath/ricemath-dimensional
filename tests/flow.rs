//! Tests of the named numbers of flow: the replay of every fixture row (routes O, X and P) and
//! the properties of route P.

mod common;

use common::Out;
use ricemath_dimensional::flow::{euler, froude, mach, reynolds, reynolds_kinematic};
use ricemath_dimensional::{Error, Float};

fn re<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    reynolds(a[0], a[1], a[2], a[3]).map(Out::Value)
}

fn re_nu<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    reynolds_kinematic(a[0], a[1], a[2]).map(Out::Value)
}

fn ma<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    mach(a[0], a[1]).map(Out::Value)
}

fn fr<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    froude(a[0], a[1], a[2]).map(Out::Value)
}

fn eu<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    euler(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn reynolds_replays() {
    assert_eq!(
        common::replay::<f64, _>("reynolds", re).counts(),
        (33, 16, 17)
    );
    assert_eq!(
        common::replay::<f32, _>("reynolds", re).counts(),
        (33, 16, 17)
    );
}

#[test]
fn reynolds_kinematic_replays() {
    let r = common::replay::<f64, _>("reynolds_kinematic", re_nu);
    assert_eq!(r.counts(), (25, 12, 13));
    let r = common::replay::<f32, _>("reynolds_kinematic", re_nu);
    assert_eq!(r.counts(), (25, 12, 13));
}

#[test]
fn mach_replays() {
    assert_eq!(common::replay::<f64, _>("mach", ma).counts(), (20, 7, 13));
    assert_eq!(common::replay::<f32, _>("mach", ma).counts(), (20, 7, 13));
}

#[test]
fn froude_replays() {
    assert_eq!(
        common::replay::<f64, _>("froude", fr).counts(),
        (28, 11, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("froude", fr).counts(),
        (28, 11, 17)
    );
}

#[test]
fn euler_replays() {
    assert_eq!(common::replay::<f64, _>("euler", eu).counts(), (28, 11, 17));
    assert_eq!(common::replay::<f32, _>("euler", eu).counts(), (28, 11, 17));
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(f64::MIN_POSITIVE)
}

/// Route P: the Reynolds number from `mu` equals the one from `nu = mu / rho` within a few
/// roundings; `Fr^2 = v^2 / (g l)`; a zero speed gives exact 0.
#[test]
fn flow_properties() {
    let (rho, v, l, mu) = (998.2_f64, 1.5, 0.05, 1.002e-3);
    let a = reynolds(rho, v, l, mu).unwrap();
    let b = reynolds_kinematic(v, l, mu / rho).unwrap();
    assert!(rel(a, b) <= 8.0 * f64::EPSILON, "{a} {b}");
    let f = froude(2.0_f64, 9.806_65, 0.5).unwrap();
    assert!(rel(f * f, 4.0 / (9.806_65 * 0.5)) <= 8.0 * f64::EPSILON);
    assert_eq!(mach(0.0_f32, 340.0).map(f32::to_bits), Ok(0));
    assert_eq!(euler(0.0_f64, 1.0, 2.0).map(f64::to_bits), Ok(0));
}

/// Route P: a factor of 2 in the speed doubles Re and Ma exactly and quarters Eu exactly
/// (powers of two do not round).
#[test]
fn powers_of_two_are_exact() {
    let a = reynolds(1.2_f32, 3.0, 0.7, 1.8e-5).unwrap();
    let b = reynolds(1.2_f32, 6.0, 0.7, 1.8e-5).unwrap();
    assert_eq!((2.0 * a).to_bits(), b.to_bits());
    let a = euler(150.0_f64, 1.2, 3.0).unwrap();
    let b = euler(150.0_f64, 1.2, 6.0).unwrap();
    assert_eq!((0.25 * a).to_bits(), b.to_bits());
}
