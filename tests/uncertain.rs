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

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1e-300),
        "{actual} != {expected}"
    );
}
fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|s| s.parse().unwrap()).collect()
}

#[test]
fn reference_derivatives_and_variances() {
    // Given independent 50-digit references, when replayed, then every gradient and deviation agrees.
    let mut count = 0;
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let values = numbers(fields[1]);
        let deviations = numbers(fields[2]);
        let r: f64 = fields[3].parse().unwrap();
        let expected = numbers(fields[4]);
        let deviation = fields[5].parse().unwrap();
        let tolerance = fields[6].parse().unwrap();
        let (gradient, output) = match fields[0] {
            "flow::reynolds" => {
                let values: [f64; 4] = values.try_into().unwrap();
                let deviations: [f64; 4] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::flow::reynolds_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "flow::reynolds_kinematic" => {
                let values: [f64; 3] = values.try_into().unwrap();
                let deviations: [f64; 3] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::flow::reynolds_kinematic_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "flow::mach" => {
                let values: [f64; 2] = values.try_into().unwrap();
                let deviations: [f64; 2] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result =
                    ricemath_dimensional::flow::mach_propagate(values, deviations, Some(matrix))
                        .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "flow::froude" => {
                let values: [f64; 3] = values.try_into().unwrap();
                let deviations: [f64; 3] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result =
                    ricemath_dimensional::flow::froude_propagate(values, deviations, Some(matrix))
                        .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "flow::euler" => {
                let values: [f64; 3] = values.try_into().unwrap();
                let deviations: [f64; 3] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result =
                    ricemath_dimensional::flow::euler_propagate(values, deviations, Some(matrix))
                        .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "forces::strouhal" => {
                let values: [f64; 3] = values.try_into().unwrap();
                let deviations: [f64; 3] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::forces::strouhal_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "forces::knudsen" => {
                let values: [f64; 2] = values.try_into().unwrap();
                let deviations: [f64; 2] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::forces::knudsen_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "forces::weber" => {
                let values: [f64; 4] = values.try_into().unwrap();
                let deviations: [f64; 4] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result =
                    ricemath_dimensional::forces::weber_propagate(values, deviations, Some(matrix))
                        .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "forces::capillary" => {
                let values: [f64; 3] = values.try_into().unwrap();
                let deviations: [f64; 3] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::forces::capillary_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "forces::bond" => {
                let values: [f64; 4] = values.try_into().unwrap();
                let deviations: [f64; 4] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result =
                    ricemath_dimensional::forces::bond_propagate(values, deviations, Some(matrix))
                        .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "convection::grashof" => {
                let values: [f64; 5] = values.try_into().unwrap();
                let deviations: [f64; 5] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::convection::grashof_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "convection::rayleigh" => {
                let values: [f64; 6] = values.try_into().unwrap();
                let deviations: [f64; 6] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::convection::rayleigh_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "convection::richardson" => {
                let values: [f64; 5] = values.try_into().unwrap();
                let deviations: [f64; 5] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::convection::richardson_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            "convection::eckert" => {
                let values: [f64; 3] = values.try_into().unwrap();
                let deviations: [f64; 3] = deviations.try_into().unwrap();
                let matrix =
                    std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { r }));
                let result = ricemath_dimensional::convection::eckert_propagate(
                    values,
                    deviations,
                    Some(matrix),
                )
                .unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }
            name => panic!("unexpected reference {name}"),
        };
        for (actual, expected) in gradient.into_iter().zip(expected) {
            close(actual, expected, tolerance);
        }
        close(output, deviation, tolerance);
        count += 1;
    }
    assert_eq!(count, 56);
}

#[test]
fn reynolds_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::flow::{reynolds, reynolds_propagate, reynolds_u};
    let values = [1.25_f64; 4];
    let plain = reynolds(values[0], values[1], values[2], values[3]).unwrap();
    let exact = reynolds_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
        Measured::exact(values[3]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = reynolds_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
        Measured::new(values[3], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 4];
    let plain32 = reynolds(values32[0], values32[1], values32[2], values32[3]).unwrap();
    let uncertain32 = reynolds_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
        Measured::new(values32[3], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = reynolds_propagate([1.25_f64; 4], [f64::from(0.001_f32); 4], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[0] = 0.001;
    let output = reynolds_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "rho");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        reynolds_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[1] = 0.001;
    let output = reynolds_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        reynolds_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[1] = 0.0;
    let result = reynolds_propagate(zero, [0.0001; 4], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = reynolds(zero[0], zero[1], zero[2], zero[3]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[2] = 0.001;
    let output = reynolds_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        reynolds_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[3] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[3] = 0.001;
    let output = reynolds_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "mu");
    let mut bad = values;
    bad[3] = -1.0;
    assert!(matches!(
        reynolds_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn reynolds_kinematic_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::flow::{
        reynolds_kinematic, reynolds_kinematic_propagate, reynolds_kinematic_u,
    };
    let values = [1.25_f64; 3];
    let plain = reynolds_kinematic(values[0], values[1], values[2]).unwrap();
    let exact = reynolds_kinematic_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = reynolds_kinematic_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 3];
    let plain32 = reynolds_kinematic(values32[0], values32[1], values32[2]).unwrap();
    let uncertain32 = reynolds_kinematic_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted =
        reynolds_kinematic_propagate([1.25_f64; 3], [f64::from(0.001_f32); 3], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[0] = 0.001;
    let output = reynolds_kinematic_propagate(near, deviations, None)
        .unwrap()
        .output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        reynolds_kinematic_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[0] = 0.0;
    let result = reynolds_kinematic_propagate(zero, [0.0001; 3], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = reynolds_kinematic(zero[0], zero[1], zero[2]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[1] = 0.001;
    let output = reynolds_kinematic_propagate(near, deviations, None)
        .unwrap()
        .output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        reynolds_kinematic_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[2] = 0.001;
    let output = reynolds_kinematic_propagate(near, deviations, None)
        .unwrap()
        .output;
    assert_eq!(output.warning.unwrap().input, "nu");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        reynolds_kinematic_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn mach_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::flow::{mach, mach_propagate, mach_u};
    let values = [1.25_f64; 2];
    let plain = mach(values[0], values[1]).unwrap();
    let exact = mach_u(Measured::exact(values[0]), Measured::exact(values[1])).unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = mach_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 2];
    let plain32 = mach(values32[0], values32[1]).unwrap();
    let uncertain32 = mach_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = mach_propagate([1.25_f64; 2], [f64::from(0.001_f32); 2], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 2];
    deviations[0] = 0.001;
    let output = mach_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        mach_propagate(bad, [0.0; 2], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[0] = 0.0;
    let result = mach_propagate(zero, [0.0001; 2], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = mach(zero[0], zero[1]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 2];
    deviations[1] = 0.001;
    let output = mach_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "c");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        mach_propagate(bad, [0.0; 2], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn froude_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::flow::{froude, froude_propagate, froude_u};
    let values = [1.25_f64; 3];
    let plain = froude(values[0], values[1], values[2]).unwrap();
    let exact = froude_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = froude_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 3];
    let plain32 = froude(values32[0], values32[1], values32[2]).unwrap();
    let uncertain32 = froude_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = froude_propagate([1.25_f64; 3], [f64::from(0.001_f32); 3], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[0] = 0.001;
    let output = froude_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        froude_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[0] = 0.0;
    let result = froude_propagate(zero, [0.0001; 3], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = froude(zero[0], zero[1], zero[2]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[1] = 0.001;
    let output = froude_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "g");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        froude_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[2] = 0.001;
    let output = froude_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        froude_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn euler_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::flow::{euler, euler_propagate, euler_u};
    let values = [1.25_f64; 3];
    let plain = euler(values[0], values[1], values[2]).unwrap();
    let exact = euler_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = euler_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 3];
    let plain32 = euler(values32[0], values32[1], values32[2]).unwrap();
    let uncertain32 = euler_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = euler_propagate([1.25_f64; 3], [f64::from(0.001_f32); 3], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut zero = values;
    zero[0] = 0.0;
    let result = euler_propagate(zero, [0.0001; 3], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = euler(zero[0], zero[1], zero[2]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[1] = 0.001;
    let output = euler_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "rho");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        euler_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[2] = 0.001;
    let output = euler_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        euler_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn strouhal_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::forces::{strouhal, strouhal_propagate, strouhal_u};
    let values = [1.25_f64; 3];
    let plain = strouhal(values[0], values[1], values[2]).unwrap();
    let exact = strouhal_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = strouhal_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 3];
    let plain32 = strouhal(values32[0], values32[1], values32[2]).unwrap();
    let uncertain32 = strouhal_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = strouhal_propagate([1.25_f64; 3], [f64::from(0.001_f32); 3], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[0] = 0.001;
    let output = strouhal_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "f");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        strouhal_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[0] = 0.0;
    let result = strouhal_propagate(zero, [0.0001; 3], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = strouhal(zero[0], zero[1], zero[2]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[1] = 0.001;
    let output = strouhal_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        strouhal_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[2] = 0.001;
    let output = strouhal_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        strouhal_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn knudsen_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::forces::{knudsen, knudsen_propagate, knudsen_u};
    let values = [1.25_f64; 2];
    let plain = knudsen(values[0], values[1]).unwrap();
    let exact = knudsen_u(Measured::exact(values[0]), Measured::exact(values[1])).unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = knudsen_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 2];
    let plain32 = knudsen(values32[0], values32[1]).unwrap();
    let uncertain32 = knudsen_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = knudsen_propagate([1.25_f64; 2], [f64::from(0.001_f32); 2], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 2];
    deviations[0] = 0.001;
    let output = knudsen_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "lambda");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        knudsen_propagate(bad, [0.0; 2], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 2];
    deviations[1] = 0.001;
    let output = knudsen_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        knudsen_propagate(bad, [0.0; 2], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn weber_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::forces::{weber, weber_propagate, weber_u};
    let values = [1.25_f64; 4];
    let plain = weber(values[0], values[1], values[2], values[3]).unwrap();
    let exact = weber_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
        Measured::exact(values[3]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = weber_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
        Measured::new(values[3], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 4];
    let plain32 = weber(values32[0], values32[1], values32[2], values32[3]).unwrap();
    let uncertain32 = weber_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
        Measured::new(values32[3], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = weber_propagate([1.25_f64; 4], [f64::from(0.001_f32); 4], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[0] = 0.001;
    let output = weber_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "rho");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        weber_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[1] = 0.001;
    let output = weber_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        weber_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[1] = 0.0;
    let result = weber_propagate(zero, [0.0001; 4], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = weber(zero[0], zero[1], zero[2], zero[3]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[2] = 0.001;
    let output = weber_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        weber_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[3] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[3] = 0.001;
    let output = weber_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "sigma");
    let mut bad = values;
    bad[3] = -1.0;
    assert!(matches!(
        weber_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn capillary_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::forces::{capillary, capillary_propagate, capillary_u};
    let values = [1.25_f64; 3];
    let plain = capillary(values[0], values[1], values[2]).unwrap();
    let exact = capillary_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = capillary_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 3];
    let plain32 = capillary(values32[0], values32[1], values32[2]).unwrap();
    let uncertain32 = capillary_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = capillary_propagate([1.25_f64; 3], [f64::from(0.001_f32); 3], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[0] = 0.001;
    let output = capillary_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "mu");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        capillary_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[1] = 0.001;
    let output = capillary_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        capillary_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[1] = 0.0;
    let result = capillary_propagate(zero, [0.0001; 3], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = capillary(zero[0], zero[1], zero[2]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[2] = 0.001;
    let output = capillary_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "sigma");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        capillary_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn bond_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::forces::{bond, bond_propagate, bond_u};
    let values = [1.25_f64; 4];
    let plain = bond(values[0], values[1], values[2], values[3]).unwrap();
    let exact = bond_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
        Measured::exact(values[3]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = bond_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
        Measured::new(values[3], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 4];
    let plain32 = bond(values32[0], values32[1], values32[2], values32[3]).unwrap();
    let uncertain32 = bond_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
        Measured::new(values32[3], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = bond_propagate([1.25_f64; 4], [f64::from(0.001_f32); 4], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut zero = values;
    zero[0] = 0.0;
    let result = bond_propagate(zero, [0.0001; 4], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = bond(zero[0], zero[1], zero[2], zero[3]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[1] = 0.001;
    let output = bond_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "g");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        bond_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[2] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[2] = 0.001;
    let output = bond_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[2] = -1.0;
    assert!(matches!(
        bond_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[3] = 0.001;
    let mut deviations = [0.0; 4];
    deviations[3] = 0.001;
    let output = bond_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "sigma");
    let mut bad = values;
    bad[3] = -1.0;
    assert!(matches!(
        bond_propagate(bad, [0.0; 4], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn grashof_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::convection::{grashof, grashof_propagate, grashof_u};
    let values = [1.25_f64; 5];
    let plain = grashof(values[0], values[1], values[2], values[3], values[4]).unwrap();
    let exact = grashof_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
        Measured::exact(values[3]),
        Measured::exact(values[4]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = grashof_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
        Measured::new(values[3], 0.001).unwrap(),
        Measured::new(values[4], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 5];
    let plain32 = grashof(
        values32[0],
        values32[1],
        values32[2],
        values32[3],
        values32[4],
    )
    .unwrap();
    let uncertain32 = grashof_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
        Measured::new(values32[3], 0.001).unwrap(),
        Measured::new(values32[4], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = grashof_propagate([1.25_f64; 5], [f64::from(0.001_f32); 5], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 5];
    deviations[0] = 0.001;
    let output = grashof_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "g");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        grashof_propagate(bad, [0.0; 5], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[1] = 0.0;
    let result = grashof_propagate(zero, [0.0001; 5], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = grashof(zero[0], zero[1], zero[2], zero[3], zero[4]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut zero = values;
    zero[2] = 0.0;
    let result = grashof_propagate(zero, [0.0001; 5], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = grashof(zero[0], zero[1], zero[2], zero[3], zero[4]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[3] = 0.001;
    let mut deviations = [0.0; 5];
    deviations[3] = 0.001;
    let output = grashof_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[3] = -1.0;
    assert!(matches!(
        grashof_propagate(bad, [0.0; 5], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[4] = 0.001;
    let mut deviations = [0.0; 5];
    deviations[4] = 0.001;
    let output = grashof_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "nu");
    let mut bad = values;
    bad[4] = -1.0;
    assert!(matches!(
        grashof_propagate(bad, [0.0; 5], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn rayleigh_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::convection::{rayleigh, rayleigh_propagate, rayleigh_u};
    let values = [1.25_f64; 6];
    let plain = rayleigh(
        values[0], values[1], values[2], values[3], values[4], values[5],
    )
    .unwrap();
    let exact = rayleigh_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
        Measured::exact(values[3]),
        Measured::exact(values[4]),
        Measured::exact(values[5]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = rayleigh_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
        Measured::new(values[3], 0.001).unwrap(),
        Measured::new(values[4], 0.001).unwrap(),
        Measured::new(values[5], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 6];
    let plain32 = rayleigh(
        values32[0],
        values32[1],
        values32[2],
        values32[3],
        values32[4],
        values32[5],
    )
    .unwrap();
    let uncertain32 = rayleigh_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
        Measured::new(values32[3], 0.001).unwrap(),
        Measured::new(values32[4], 0.001).unwrap(),
        Measured::new(values32[5], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = rayleigh_propagate([1.25_f64; 6], [f64::from(0.001_f32); 6], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 6];
    deviations[0] = 0.001;
    let output = rayleigh_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "g");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        rayleigh_propagate(bad, [0.0; 6], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[1] = 0.0;
    let result = rayleigh_propagate(zero, [0.0001; 6], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = rayleigh(zero[0], zero[1], zero[2], zero[3], zero[4], zero[5]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut zero = values;
    zero[2] = 0.0;
    let result = rayleigh_propagate(zero, [0.0001; 6], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = rayleigh(zero[0], zero[1], zero[2], zero[3], zero[4], zero[5]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[3] = 0.001;
    let mut deviations = [0.0; 6];
    deviations[3] = 0.001;
    let output = rayleigh_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[3] = -1.0;
    assert!(matches!(
        rayleigh_propagate(bad, [0.0; 6], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[4] = 0.001;
    let mut deviations = [0.0; 6];
    deviations[4] = 0.001;
    let output = rayleigh_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "nu");
    let mut bad = values;
    bad[4] = -1.0;
    assert!(matches!(
        rayleigh_propagate(bad, [0.0; 6], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[5] = 0.001;
    let mut deviations = [0.0; 6];
    deviations[5] = 0.001;
    let output = rayleigh_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "alpha");
    let mut bad = values;
    bad[5] = -1.0;
    assert!(matches!(
        rayleigh_propagate(bad, [0.0; 6], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn richardson_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::convection::{richardson, richardson_propagate, richardson_u};
    let values = [1.25_f64; 5];
    let plain = richardson(values[0], values[1], values[2], values[3], values[4]).unwrap();
    let exact = richardson_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
        Measured::exact(values[3]),
        Measured::exact(values[4]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = richardson_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
        Measured::new(values[3], 0.001).unwrap(),
        Measured::new(values[4], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 5];
    let plain32 = richardson(
        values32[0],
        values32[1],
        values32[2],
        values32[3],
        values32[4],
    )
    .unwrap();
    let uncertain32 = richardson_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
        Measured::new(values32[3], 0.001).unwrap(),
        Measured::new(values32[4], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = richardson_propagate([1.25_f64; 5], [f64::from(0.001_f32); 5], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 5];
    deviations[0] = 0.001;
    let output = richardson_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "g");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        richardson_propagate(bad, [0.0; 5], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[1] = 0.0;
    let result = richardson_propagate(zero, [0.0001; 5], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = richardson(zero[0], zero[1], zero[2], zero[3], zero[4]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut zero = values;
    zero[2] = 0.0;
    let result = richardson_propagate(zero, [0.0001; 5], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = richardson(zero[0], zero[1], zero[2], zero[3], zero[4]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[3] = 0.001;
    let mut deviations = [0.0; 5];
    deviations[3] = 0.001;
    let output = richardson_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "l");
    let mut bad = values;
    bad[3] = -1.0;
    assert!(matches!(
        richardson_propagate(bad, [0.0; 5], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut near = values;
    near[4] = 0.001;
    let mut deviations = [0.0; 5];
    deviations[4] = 0.001;
    let output = richardson_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[4] = -1.0;
    assert!(matches!(
        richardson_propagate(bad, [0.0; 5], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn eckert_bits_exact_limits_and_zero_slopes() {
    // Given each input and its limits, when propagated, then bits, exactness and warnings agree.
    use ricemath_dimensional::convection::{eckert, eckert_propagate, eckert_u};
    let values = [1.25_f64; 3];
    let plain = eckert(values[0], values[1], values[2]).unwrap();
    let exact = eckert_u(
        Measured::exact(values[0]),
        Measured::exact(values[1]),
        Measured::exact(values[2]),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = eckert_u(
        Measured::new(values[0], 0.001).unwrap(),
        Measured::new(values[1], 0.001).unwrap(),
        Measured::new(values[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain.to_bits(), uncertain.value.to_bits());
    let values32 = [1.25_f32; 3];
    let plain32 = eckert(values32[0], values32[1], values32[2]).unwrap();
    let uncertain32 = eckert_u(
        Measured::new(values32[0], 0.001).unwrap(),
        Measured::new(values32[1], 0.001).unwrap(),
        Measured::new(values32[2], 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(plain32.to_bits(), uncertain32.value.to_bits());
    let promoted = eckert_propagate([1.25_f64; 3], [f64::from(0.001_f32); 3], None).unwrap();
    assert_eq!(
        uncertain32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    let mut near = values;
    near[0] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[0] = 0.001;
    let output = eckert_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "v");
    let mut bad = values;
    bad[0] = -1.0;
    assert!(matches!(
        eckert_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
    let mut zero = values;
    zero[0] = 0.0;
    let result = eckert_propagate(zero, [0.0001; 3], None).unwrap();
    assert!(result.gradient.iter().all(|x| x.is_finite()));
    let direct = eckert(zero[0], zero[1], zero[2]).unwrap();
    assert_eq!(result.output.value.to_bits(), direct.to_bits());
    let mut near = values;
    near[1] = 0.001;
    let mut deviations = [0.0; 3];
    deviations[1] = 0.001;
    let output = eckert_propagate(near, deviations, None).unwrap().output;
    assert_eq!(output.warning.unwrap().input, "cp");
    let mut bad = values;
    bad[1] = -1.0;
    assert!(matches!(
        eckert_propagate(bad, [0.0; 3], None),
        Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
    ));
}

#[test]
fn invalid_deviations_correlations_and_display() {
    use ricemath_dimensional::uncertain::{Unavailable, Uncertain, UncertainError, Warning};
    for u in [-1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Measured::new(1.0, u).unwrap_err().to_string(),
            "std_dev is negative, infinite or NaN"
        );
        assert!(matches!(
            flow::mach_propagate([1.0, 2.0], [u, 0.0], None),
            Err(UncertainError::BadStdDev { input: "v" })
        ));
    }
    assert!(Measured::new(f64::NAN, 0.0).is_ok());
    for matrix in [
        [[1.0, 0.2], [0.3, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.1], [1.1, 1.0]],
        [[1.0, f64::NAN], [f64::NAN, 1.0]],
    ] {
        assert!(matches!(
            flow::mach_propagate([1.0, 2.0], [0.1, 0.1], Some(matrix)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let indefinite = [[1.0, -0.9, -0.9], [-0.9, 1.0, -0.9], [-0.9, -0.9, 1.0]];
    assert!(flow::euler_propagate([1.0; 3], [0.1; 3], Some(indefinite)).is_err());
    for r in [-1.0, 1.0] {
        let output =
            flow::mach_propagate([1.0, 1.0], [0.1, 0.1], Some([[1.0, r], [r, 1.0]])).unwrap();
        assert_eq!(output.output.std_dev, if r > 0.0 { 0.0 } else { 0.2 });
    }
    let warning = Warning {
        kind: WarningKind::NearLimit,
        input: "v",
    };
    assert_eq!(warning.to_string(), "near_limit: v");
    assert_eq!(
        Uncertain {
            value: 1,
            std_dev: 2,
            warning: Some(warning)
        }
        .to_string(),
        "1 +/- 2 (warning: near_limit: v)"
    );
    assert_eq!(Unavailable { reason: "dt" }.to_string(), "unavailable: dt");
}

#[test]
fn eckert_jump_from_both_sides_and_exact_inputs() {
    // Given either side of the excluded pole, when two sigma reaches it, then the output is unavailable.
    use ricemath_dimensional::{
        convection::{eckert_propagate, eckert_u},
        uncertain::UncertainError,
    };
    for dt in [-0.01, 0.01] {
        assert!(matches!(
            eckert_u(
                Measured::exact(1.0),
                Measured::exact(1.0),
                Measured::new(dt, 0.01).unwrap()
            ),
            Err(UncertainError::Unavailable(_))
        ));
        assert!(
            eckert_propagate([1.0, 1.0, dt], [0.0, 0.0, 0.01], None)
                .unwrap_err()
                .to_string()
                .contains("dt")
        );
        assert!(
            eckert_u(
                Measured::exact(1.0),
                Measured::exact(1.0),
                Measured::exact(dt)
            )
            .unwrap()
            .std_dev
                == 0.0
        );
    }
}

#[test]
fn extreme_scaling_and_exact_input_derivatives() {
    let result = flow::reynolds_propagate([1e200, 1e-200, 1.0, 1.0], [0.0; 4], None).unwrap();
    assert!(result.gradient.iter().all(|v| v.is_finite()));
    close(result.gradient[1], 1e200, 1e-14);
    let exact = flow::mach_u(Measured::exact(1e-310_f64), Measured::exact(1e-310)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
    assert!(flow::mach_propagate([1e-310, 1e-310], [0.0; 2], None).is_err());
    assert!(
        flow::mach_u(
            Measured::new(1e308_f64, 1e308).unwrap(),
            Measured::exact(1e-1)
        )
        .is_err()
    );
}

fn random_normal(state: &mut u64) -> f64 {
    let mut uniform = || {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        f64::from(u32::try_from(*state >> 32).unwrap()) / 4294967296.0
    };
    libm::sqrt(-2.0 * libm::log(uniform().max(1e-10)))
        * libm::cos(2.0 * core::f64::consts::PI * uniform())
}

#[test]
fn monte_carlo_five_functions_and_linked_inputs() {
    // Given fixed-seed samples, when plain calls run, then first-order deviations match within sampling noise.
    let mut state = 41812_u64;
    let mut sums = [0.0; 5];
    let mut squares = [0.0; 5];
    for _ in 0..40000 {
        let a = random_normal(&mut state);
        let b = random_normal(&mut state);
        let c = random_normal(&mut state);
        let x = 2.0 + 0.0002 * a;
        let y = 3.0 + 0.0003 * (0.5 * a + libm::sqrt(0.75) * b);
        let z = 4.0 + 0.0004 * c;
        let sample = [
            flow::mach(x, y).unwrap(),
            flow::froude(x, 3.0, z).unwrap(),
            ricemath_dimensional::forces::bond(x, 3.0, z, 5.0).unwrap(),
            ricemath_dimensional::convection::grashof(1.0, x, 3.0, z, 5.0).unwrap(),
            ricemath_dimensional::forces::weber(1.0, x, z, 5.0).unwrap(),
        ];
        for ((sum, square), value) in sums.iter_mut().zip(&mut squares).zip(sample) {
            *sum += value;
            *square += value * value;
        }
    }
    let expected = [
        flow::mach_propagate([2.0, 3.0], [0.0002, 0.0003], Some([[1.0, 0.5], [0.5, 1.0]]))
            .unwrap()
            .output
            .std_dev,
        flow::froude_propagate([2.0, 3.0, 4.0], [0.0002, 0.0, 0.0004], None)
            .unwrap()
            .output
            .std_dev,
        ricemath_dimensional::forces::bond_propagate(
            [2.0, 3.0, 4.0, 5.0],
            [0.0002, 0.0, 0.0004, 0.0],
            None,
        )
        .unwrap()
        .output
        .std_dev,
        ricemath_dimensional::convection::grashof_propagate(
            [1.0, 2.0, 3.0, 4.0, 5.0],
            [0.0, 0.0002, 0.0, 0.0004, 0.0],
            None,
        )
        .unwrap()
        .output
        .std_dev,
        ricemath_dimensional::forces::weber_propagate(
            [1.0, 2.0, 4.0, 5.0],
            [0.0, 0.0002, 0.0004, 0.0],
            None,
        )
        .unwrap()
        .output
        .std_dev,
    ];
    for ((sum, square), expected) in sums.into_iter().zip(squares).zip(expected) {
        let deviation = libm::sqrt((square - sum * sum / 40000.0) / 39999.0);
        close(deviation, expected, 0.02);
    }
}
