//! Replay of every mass fixture (routes O, X and P) and route P properties.

mod common;

use common::Out;
use ricemath_dimensional::mass::{lewis, mass_peclet, schmidt, sherwood};
use ricemath_dimensional::{Error, Float};

fn x_schmidt<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    schmidt(a[0], a[1]).map(Out::Value)
}

#[test]
fn schmidt_replays() {
    assert_eq!(
        common::replay::<f64, _>("schmidt", x_schmidt).counts(),
        (20, 8, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("schmidt", x_schmidt).counts(),
        (20, 8, 12)
    );
}

fn x_sherwood<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    sherwood(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn sherwood_replays() {
    assert_eq!(
        common::replay::<f64, _>("sherwood", x_sherwood).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("sherwood", x_sherwood).counts(),
        (25, 12, 13)
    );
}

fn x_lewis<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    lewis(a[0], a[1]).map(Out::Value)
}

#[test]
fn lewis_replays() {
    assert_eq!(
        common::replay::<f64, _>("lewis", x_lewis).counts(),
        (20, 8, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("lewis", x_lewis).counts(),
        (20, 8, 12)
    );
}

fn x_mass_peclet<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    mass_peclet(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn mass_peclet_replays() {
    assert_eq!(
        common::replay::<f64, _>("mass_peclet", x_mass_peclet).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("mass_peclet", x_mass_peclet).counts(),
        (25, 12, 13)
    );
}

// Route P: Sc = Le * (nu / alpha), including unequal diffusivities and exact zero factors.
macro_rules! properties {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            let cases: [($t, $t, $t); 2] = [(1.7, 0.3, 0.07), (0.13, 2.7, 1.1)];
            for (nu, alpha, d) in cases {
                let sc = schmidt::<$t>(nu, d).unwrap();
                let via_le = lewis::<$t>(alpha, d).unwrap() * (nu / alpha);
                assert!((sc - via_le).abs() <= 8.0 * <$t>::EPSILON * sc.abs());
            }
            assert_eq!(sherwood::<$t>(0.0, 1.0, 2.0).unwrap().to_bits(), 0);
            assert_eq!(mass_peclet::<$t>(0.0, 1.0, 2.0).unwrap().to_bits(), 0);
        }
    };
}
properties!(properties_f64, f64);
properties!(properties_f32, f32);
