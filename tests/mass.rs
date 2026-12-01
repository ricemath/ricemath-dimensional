//! Given the mass fixtures, replay every row for both types through routes O, X and P.

mod common;

use common::Out;
use ricemath_dimensional::flow::reynolds;
use ricemath_dimensional::mass::{lewis, mass_peclet, schmidt, sherwood};
use ricemath_dimensional::{Error, Float};

fn sc<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    schmidt(a[0], a[1]).map(Out::Value)
}

fn sh<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    sherwood(a[0], a[1], a[2]).map(Out::Value)
}

fn le<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    lewis(a[0], a[1]).map(Out::Value)
}

fn pe<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    mass_peclet(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn schmidt_replays() {
    assert!(common::replay::<f64, _>("schmidt", sc).counts().0 > 0);
    assert!(common::replay::<f32, _>("schmidt", sc).counts().0 > 0);
}

#[test]
fn sherwood_replays() {
    assert!(common::replay::<f64, _>("sherwood", sh).counts().0 > 0);
    assert!(common::replay::<f32, _>("sherwood", sh).counts().0 > 0);
}

#[test]
fn lewis_replays() {
    assert!(common::replay::<f64, _>("lewis", le).counts().0 > 0);
    assert!(common::replay::<f32, _>("lewis", le).counts().0 > 0);
}

#[test]
fn mass_peclet_replays() {
    assert!(common::replay::<f64, _>("mass_peclet", pe).counts().0 > 0);
    assert!(common::replay::<f32, _>("mass_peclet", pe).counts().0 > 0);
}

fn close<T: Float>(a: T, b: T) {
    let scale = if a.abs() > b.abs() { a.abs() } else { b.abs() };
    assert!((a - b).abs() <= T::from_f64(16.0) * T::EPSILON * scale);
}

fn identities<T: Float>() {
    // Test numbers in a coherent unit system; no material property data.
    let (rho, v, l, mu, alpha, d) = (2.5, 1.3, 0.7, 0.9, 0.6, 0.11);
    let (rho, v, l, mu, alpha, d) = (
        T::from_f64(rho),
        T::from_f64(v),
        T::from_f64(l),
        T::from_f64(mu),
        T::from_f64(alpha),
        T::from_f64(d),
    );
    let nu = mu / rho;
    let sc = schmidt(nu, d).unwrap();
    close(sc, lewis(alpha, d).unwrap() * (nu / alpha));
    close(
        mass_peclet(v, l, d).unwrap(),
        reynolds(rho, v, l, mu).unwrap() * sc,
    );
    close(sherwood(v, l, d).unwrap(), mass_peclet(v, l, d).unwrap());
}

/// Given positive test factors, when composing the numbers, then the defining identities hold.
#[test]
fn mass_identities() {
    identities::<f32>();
    identities::<f64>();
}

fn name<T>(r: Result<T, Error>) -> &'static str {
    match r.map(|_| ()) {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

/// Given several invalid inputs, when evaluated, then the first argument error wins, even at zero.
#[test]
fn input_rules_in_signature_order() {
    assert_eq!(name(schmidt(f64::NAN, 0.0)), "nu");
    assert_eq!(name(schmidt(1.0_f64, -0.0)), "d");
    assert_eq!(name(lewis(f32::INFINITY, 0.0)), "alpha");
    assert_eq!(name(lewis(1.0_f32, f32::NEG_INFINITY)), "d");
    assert_eq!(name(sherwood(-1.0_f64, 0.0, 0.0)), "hm");
    assert_eq!(name(sherwood(0.0_f64, 0.0, 0.0)), "l");
    assert_eq!(name(sherwood(0.0_f64, 1.0, 0.0)), "d");
    assert_eq!(name(mass_peclet(-1.0_f32, 0.0, 0.0)), "v");
    assert_eq!(name(mass_peclet(0.0_f32, 0.0, 0.0)), "l");
    assert_eq!(name(mass_peclet(0.0_f32, 1.0, f32::NAN)), "d");
    assert_eq!(
        sherwood(-0.0_f64, 1.0, 1.0).map(|x| x.abs().to_bits()),
        Ok(0)
    );
    assert_eq!(
        mass_peclet(-0.0_f32, 1.0, 1.0).map(|x| x.abs().to_bits()),
        Ok(0)
    );
}
