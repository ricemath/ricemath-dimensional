//! Replay routes O, X and P, and properties of the heat numbers.

mod common;

use common::Out;
use ricemath_dimensional::heat::{biot, fourier, nusselt, peclet, prandtl, stanton};
use ricemath_dimensional::{Error, Float};

fn x_prandtl<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    prandtl(a[0], a[1], a[2]).map(Out::Value)
}

fn x_nusselt<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    nusselt(a[0], a[1], a[2]).map(Out::Value)
}

fn x_biot<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    biot(a[0], a[1], a[2]).map(Out::Value)
}

fn x_peclet<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    peclet(a[0], a[1], a[2]).map(Out::Value)
}

fn x_stanton<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    stanton(a[0], a[1], a[2], a[3]).map(Out::Value)
}

fn x_fourier<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    fourier(a[0], a[1], a[2]).map(Out::Value)
}

#[test]
fn all_rows_replay() {
    assert_eq!(common::replay::<f64, _>("prandtl", x_prandtl).counts(), (25, 13, 12));
    assert_eq!(common::replay::<f32, _>("prandtl", x_prandtl).counts(), (25, 13, 12));
    assert_eq!(common::replay::<f64, _>("nusselt", x_nusselt).counts(), (25, 12, 13));
    assert_eq!(common::replay::<f32, _>("nusselt", x_nusselt).counts(), (25, 12, 13));
    assert_eq!(common::replay::<f64, _>("biot", x_biot).counts(), (25, 12, 13));
    assert_eq!(common::replay::<f32, _>("biot", x_biot).counts(), (25, 12, 13));
    assert_eq!(common::replay::<f64, _>("peclet", x_peclet).counts(), (25, 12, 13));
    assert_eq!(common::replay::<f32, _>("peclet", x_peclet).counts(), (25, 12, 13));
    assert_eq!(common::replay::<f64, _>("stanton", x_stanton).counts(), (32, 15, 17));
    assert_eq!(common::replay::<f32, _>("stanton", x_stanton).counts(), (32, 15, 17));
    assert_eq!(common::replay::<f64, _>("fourier", x_fourier).counts(), (29, 12, 13));
    assert_eq!(common::replay::<f32, _>("fourier", x_fourier).counts(), (29, 12, 17));
}
