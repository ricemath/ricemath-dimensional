//! Boundary tests for the eighth mutation group (pi, notation, rational).
//!
//! The eight mutants that the tests did not catch are equivalent through the
//! public API; see `docs/mutants/8-pi-notation.md`. This test pins the fact
//! that the capacity argument uses: the largest group (16 exponents of 16)
//! needs 512 factors on one side, and every factor must be used.
//! The reference value comes from exact mathematics: `x^256` for 16 factors
//! of `x^16`.

use ricemath_dimensional::Rational;
use ricemath_dimensional::pi::pi_value;

#[test]
fn largest_group_uses_every_factor() {
    let group = [Rational::from_int(16); 16];
    let values = [1.0001_f64; 16];
    let got = pi_value(&group, &values).expect("finite value");
    let want = 1.0001_f64.powi(256);
    assert!((got / want - 1.0).abs() < 1e-12, "{got} vs {want}");
}

#[test]
fn largest_negative_group_uses_every_factor() {
    let group = [Rational::from_int(-16); 16];
    let values = [1.0001_f64; 16];
    let got = pi_value(&group, &values).expect("finite value");
    let want = 1.0001_f64.powi(-256);
    assert!((got / want - 1.0).abs() < 1e-12, "{got} vs {want}");
}
