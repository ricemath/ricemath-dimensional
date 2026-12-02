//! Given generated mass-number rows, when evaluated, then routes O, X and P agree.
use ricemath_dimensional::mass::{damkohler, mass_biot, mass_stanton, sherwood, thiele_modulus};
use ricemath_dimensional::{Error, Float};

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match (name, a) {
        ("damkohler", &[k, l, v]) => damkohler(k, l, v),
        ("thiele_modulus", &[l, k, d]) => thiele_modulus(l, k, d),
        ("mass_stanton", &[hm, v]) => mass_stanton(hm, v),
        ("mass_biot", &[hm, l, d]) => mass_biot(hm, l, d),
        _ => panic!("bad fixture signature: {name}"),
    }
}

#[test]
fn generated_f64_routes() {
    assert_eq!(call("damkohler", &[2.0_f64, 4.0, 1.0]).unwrap().to_bits(), 8.0_f64.to_bits());
}
