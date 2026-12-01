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
    assert_eq!(
        common::replay::<f64, _>("prandtl", x_prandtl).counts(),
        (25, 13, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("prandtl", x_prandtl).counts(),
        (25, 13, 12)
    );
    assert_eq!(
        common::replay::<f64, _>("nusselt", x_nusselt).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("nusselt", x_nusselt).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f64, _>("biot", x_biot).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("biot", x_biot).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f64, _>("peclet", x_peclet).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("peclet", x_peclet).counts(),
        (25, 12, 13)
    );
    assert_eq!(
        common::replay::<f64, _>("stanton", x_stanton).counts(),
        (32, 15, 17)
    );
    assert_eq!(
        common::replay::<f32, _>("stanton", x_stanton).counts(),
        (32, 15, 17)
    );
    assert_eq!(
        common::replay::<f64, _>("fourier", x_fourier).counts(),
        (29, 12, 13)
    );
    assert_eq!(
        common::replay::<f32, _>("fourier", x_fourier).counts(),
        (29, 12, 17)
    );
}

// Exercise route P for both supported float types with independent test numbers.
macro_rules! properties {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            for h in [0.0, 1.3, 20.0] {
                assert_eq!(
                    nusselt::<$t>(h, 0.7, 2.3).map(<$t>::to_bits),
                    biot::<$t>(h, 0.7, 2.3).map(<$t>::to_bits)
                );
            }
            let a = fourier::<$t>(0.13, 3.7, 0.7).unwrap();
            let b = fourier::<$t>(0.13, 3.7, 1.4).unwrap();
            assert_eq!((a * 0.25).to_bits(), b.to_bits());
            let (rho, v, l, cp, mu, k, h) = (1.7, 2.3, 0.7, 3.1, 0.13, 0.23, 4.1);
            let re = ricemath_dimensional::flow::reynolds::<$t>(rho, v, l, mu).unwrap();
            let pr = prandtl(cp, mu, k).unwrap();
            let pe = peclet(v, l, k / (rho * cp)).unwrap();
            let st = stanton(h, rho, v, cp).unwrap();
            let nu = nusselt::<$t>(h, l, k).unwrap();
            assert!((pe - re * pr).abs() <= 8.0 * <$t>::EPSILON * pe.abs());
            assert!((st - nu / (re * pr)).abs() <= 8.0 * <$t>::EPSILON * st.abs());
        }
    };
}
properties!(heat_properties_f64, f64);
properties!(heat_properties_f32, f32);
