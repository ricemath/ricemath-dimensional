//! Routes O, X and P for the additional heat numbers.
mod common;
use ricemath_dimensional::heat::{boiling, graetz, jakob, stefan};
use ricemath_dimensional::{Error, Float};

fn value<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "jakob" => jakob(a[0], a[1], a[2]),
        "stefan" => stefan(a[0], a[1], a[2]),
        "graetz" => graetz(a[0], a[1], a[2], a[3]),
        "boiling" => boiling(a[0], a[1], a[2]),
        _ => panic!("unknown function"),
    }
}

#[test]
fn definitions() {
    assert_eq!(jakob(2.0_f64, 3.0, 4.0).unwrap().to_bits(), 1.5_f64.to_bits());
    assert_eq!(stefan(2.0_f32, 3.0, 4.0).unwrap().to_bits(), 1.5_f32.to_bits());
    assert_eq!(graetz(2.0_f64, 4.0, 8.0, 2.0).unwrap().to_bits(), 2.0_f64.to_bits());
    assert_eq!(boiling(8.0_f32, 2.0, 4.0).unwrap().to_bits(), 1.0_f32.to_bits());
}
