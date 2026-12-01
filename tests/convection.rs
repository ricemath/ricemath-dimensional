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
    assert_eq!(
        common::replay::<f64, _>("grashof", x_grashof).counts(),
        (36, 20, 11)
    );
    assert_eq!(
        common::replay::<f32, _>("grashof", x_grashof).counts(),
        (36, 20, 15)
    );
    assert_eq!(
        common::replay::<f64, _>("rayleigh", x_rayleigh).counts(),
        (40, 24, 11)
    );
    assert_eq!(
        common::replay::<f32, _>("rayleigh", x_rayleigh).counts(),
        (40, 24, 15)
    );
    assert_eq!(
        common::replay::<f64, _>("richardson", x_richardson).counts(),
        (36, 19, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("richardson", x_richardson).counts(),
        (36, 19, 16)
    );
    assert_eq!(
        common::replay::<f64, _>("eckert", x_eckert).counts(),
        (27, 11, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("eckert", x_eckert).counts(),
        (27, 11, 16)
    );
}

// Exercise route P for both supported float types, including signed zero rejection.
macro_rules! properties {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            for beta in [-0.13, 0.0, 0.13] {
                for dt in [-2.3, 0.0, 2.3] {
                    let gr = grashof(1.7 as $t, beta, dt, 0.7, 0.31).unwrap();
                    let ra = rayleigh(1.7 as $t, beta, dt, 0.7, 0.31, 0.23).unwrap();
                    let expected = gr * (0.31 / 0.23);
                    assert!((ra - expected).abs() <= 8.0 * <$t>::EPSILON * ra.abs());
                    let ri = richardson(1.7 as $t, beta, dt, 0.7, 2.1).unwrap();
                    for value in [gr, ri] {
                        assert_eq!(value > 0.0, beta * dt > 0.0);
                        assert_eq!(value < 0.0, beta * dt < 0.0);
                    }
                }
            }
            let a = grashof(1.7 as $t, 0.13, 2.3, 0.7, 0.31).unwrap();
            let b = grashof(1.7 as $t, 0.13, 2.3, 1.4, 0.31).unwrap();
            assert_eq!((a * 8.0).to_bits(), b.to_bits());
            for dt in [0.0, -0.0] {
                assert!(matches!(
                    eckert(2.0 as $t, 3.0, dt),
                    Err(Error::InvalidInput { name: "dt", .. })
                ));
            }
        }
    };
}
properties!(convection_properties_f64, f64);
properties!(convection_properties_f32, f32);
