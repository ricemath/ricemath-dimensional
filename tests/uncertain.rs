//! Uncertainty propagation: independent references, domain limits and covariance.
use ricemath_dimensional::{
    flow,
    uncertain::{Measured, WarningKind},
};

#[test]
fn measured_call_preserves_plain_value() {
    let output = flow::mach_u(Measured::new(2.0_f64, 0.1).unwrap(), Measured::exact(4.0)).unwrap();
    assert_eq!(
        output.value.to_bits(),
        flow::mach(2.0_f64, 4.0).unwrap().to_bits()
    );
    assert!((output.std_dev - 0.025).abs() < 1e-15);
    let near = flow::mach_u(Measured::new(0.1_f64, 0.1).unwrap(), Measured::exact(4.0)).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
}
