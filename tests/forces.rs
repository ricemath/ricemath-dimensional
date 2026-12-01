//! Replay of every forces fixture (routes O, X and P) and route P properties.

mod common;

use common::Out;
use ricemath_dimensional::forces::{bond, capillary, knudsen, strouhal, weber};
use ricemath_dimensional::{Error, Float};

fn x_strouhal<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    strouhal(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn strouhal_replays() {
    assert_eq!(
        common::replay::<f64, _>("strouhal", x_strouhal).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("strouhal", x_strouhal).counts(),
        (25, 12, 13)
    );
}

fn x_knudsen<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    knudsen(a[0], a[1]).map(Out::Value)
}

#[test]
fn knudsen_replays() {
    assert_eq!(
        common::replay::<f64, _>("knudsen", x_knudsen).counts(),
        (20, 8, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("knudsen", x_knudsen).counts(),
        (20, 8, 12)
    );
}

fn x_weber<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    weber(a[0], a[1], a[2], a[3]).map(Out::Value)
}

#[test]
fn weber_replays() {
    assert_eq!(
        common::replay::<f64, _>("weber", x_weber).counts(),
        (33, 16, 15)
    );
    assert_eq!(
        common::replay::<f32, _>("weber", x_weber).counts(),
        (33, 16, 17)
    );
}

fn x_capillary<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    capillary(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn capillary_replays() {
    assert_eq!(
        common::replay::<f64, _>("capillary", x_capillary).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("capillary", x_capillary).counts(),
        (25, 12, 13)
    );
}

fn x_bond<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    bond(a[0], a[1], a[2], a[3]).map(Out::Value)
}

#[test]
fn bond_replays() {
    assert_eq!(
        common::replay::<f64, _>("bond", x_bond).counts(),
        (33, 16, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("bond", x_bond).counts(),
        (33, 16, 0)
    );
}

// Route P: doubling length scales Sr and We by 2, Kn by 1/2 and Bo by 4.
macro_rules! properties {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            let sr: $t = strouhal::<$t>(3.0, 0.7, 1.3).unwrap();
            let kn: $t = knudsen::<$t>(0.3, 0.7).unwrap();
            let we: $t = weber::<$t>(1.2, 3.0, 0.7, 0.9).unwrap();
            let bo: $t = bond::<$t>(1.2, 3.0, 0.7, 0.9).unwrap();
            assert_eq!(
                strouhal::<$t>(3.0, 1.4, 1.3).unwrap().to_bits(),
                (2.0 * sr).to_bits()
            );
            assert_eq!(
                knudsen::<$t>(0.3, 1.4).unwrap().to_bits(),
                (0.5 * kn).to_bits()
            );
            assert_eq!(
                weber::<$t>(1.2, 3.0, 1.4, 0.9).unwrap().to_bits(),
                (2.0 * we).to_bits()
            );
            assert_eq!(
                bond::<$t>(1.2, 3.0, 1.4, 0.9).unwrap().to_bits(),
                (4.0 * bo).to_bits()
            );
            assert_eq!(
                bond::<$t>(-1.2, 3.0, 0.7, 0.9).unwrap().to_bits(),
                (-bo).to_bits()
            );
            assert!(bo > 0.0);
            assert_eq!(strouhal::<$t>(0.0, 1.0, 2.0).unwrap().to_bits(), 0);
            assert_eq!(weber::<$t>(1.0, 0.0, 2.0, 3.0).unwrap().to_bits(), 0);
            assert_eq!(capillary::<$t>(1.0, 0.0, 2.0).unwrap().to_bits(), 0);
            assert_eq!(bond::<$t>(0.0, 1.0, 2.0, 3.0).unwrap().to_bits(), 0);
        }
    };
}
properties!(properties_f64, f64);
properties!(properties_f32, f32);
