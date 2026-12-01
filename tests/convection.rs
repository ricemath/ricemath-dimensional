//! Replay routes O, X and P, and properties of the convection numbers.

mod common;

use common::Out;
use ricemath_dimensional::convection::{eckert, grashof, rayleigh, richardson};
use ricemath_dimensional::{Error, Float};

fn x_grashof<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    grashof(a[0], a[1], a[2], a[3], a[4]).map(Out::Value)
}

fn x_rayleigh<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    rayleigh(a[0], a[1], a[2], a[3], a[4], a[5]).map(Out::Value)
}

fn x_richardson<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    richardson(a[0], a[1], a[2], a[3], a[4]).map(Out::Value)
}

fn x_eckert<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    eckert(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn all_rows_replay() {
    assert_eq!(common::replay::<f64, _>("grashof", x_grashof).counts(), (36, 20, 11));
    assert_eq!(common::replay::<f32, _>("grashof", x_grashof).counts(), (36, 20, 15));
    assert_eq!(common::replay::<f64, _>("rayleigh", x_rayleigh).counts(), (40, 24, 11));
    assert_eq!(common::replay::<f32, _>("rayleigh", x_rayleigh).counts(), (40, 24, 15));
    assert_eq!(common::replay::<f64, _>("richardson", x_richardson).counts(), (36, 19, 12));
    assert_eq!(common::replay::<f32, _>("richardson", x_richardson).counts(), (36, 19, 16));
    assert_eq!(common::replay::<f64, _>("eckert", x_eckert).counts(), (27, 11, 12));
    assert_eq!(common::replay::<f32, _>("eckert", x_eckert).counts(), (27, 11, 16));
}
