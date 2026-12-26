//! The shared measured-value type of the core crate goes into the `_u` functions with no conversion.
use num_core::measured::Measured as CoreMeasured;
use ricemath_dimensional::mach_u;
use ricemath_dimensional::uncertain::{Fraction, Measured, UncertainError};

#[test]
fn core_measured_goes_into_u_function() {
    let v: CoreMeasured<f64> = CoreMeasured::new(6.0, 0.1).unwrap();
    let a: CoreMeasured<f64> = CoreMeasured::new(3.0, 0.1).unwrap();
    let r = mach_u(v, a).unwrap();
    assert_eq!(r.value, 2.0);
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m: Measured<f64> = Measured::from_fraction(Fraction::new(1, 2).unwrap()).unwrap();
    assert_eq!(m.value(), 0.5);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn bad_std_dev_text_is_kept() {
    let f = || -> Result<Measured<f64>, UncertainError> { Ok(Measured::new(1.0_f64, -1.0)?) };
    let e = f().unwrap_err();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
