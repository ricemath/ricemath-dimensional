//! Uncertainty propagation: independent references, domain limits and covariance.
use ricemath_dimensional::{
    convection, flow, forces, heat, mass,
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
        macro_rules! replay {
            ($module:ident::$function:ident, $n:expr) => {{
                let values: [f64; $n] = values.as_slice().try_into().unwrap();
                let deviations: [f64; $n] = deviations.as_slice().try_into().unwrap();
                let matrix = core::array::from_fn(|i| {
                    core::array::from_fn(|j| if i == j { 1.0 } else { r })
                });
                let result = $module::$function(values, deviations, Some(matrix)).unwrap();
                (result.gradient.to_vec(), result.output.std_dev)
            }};
        }
        let (gradient, output) = match fields[0] {
            "flow::reynolds" => replay!(flow::reynolds_propagate, 4),
            "flow::reynolds_kinematic" => replay!(flow::reynolds_kinematic_propagate, 3),
            "flow::mach" => replay!(flow::mach_propagate, 2),
            "flow::froude" => replay!(flow::froude_propagate, 3),
            "flow::euler" => replay!(flow::euler_propagate, 3),
            "forces::strouhal" => replay!(forces::strouhal_propagate, 3),
            "forces::knudsen" => replay!(forces::knudsen_propagate, 2),
            "forces::weber" => replay!(forces::weber_propagate, 4),
            "forces::capillary" => replay!(forces::capillary_propagate, 3),
            "forces::bond" => replay!(forces::bond_propagate, 4),
            "forces::archimedes" => replay!(forces::archimedes_propagate, 5),
            "forces::galilei" => replay!(forces::galilei_propagate, 3),
            "forces::morton" => replay!(forces::morton_propagate, 5),
            "forces::ohnesorge" => replay!(forces::ohnesorge_propagate, 4),
            "forces::dean" => replay!(forces::dean_propagate, 5),
            "forces::rossby" => replay!(forces::rossby_propagate, 3),
            "forces::ekman" => replay!(forces::ekman_propagate, 3),
            "forces::cauchy" => replay!(forces::cauchy_propagate, 3),
            "forces::stokes_number" => replay!(forces::stokes_number_propagate, 3),
            "forces::hartmann" => replay!(forces::hartmann_propagate, 4),
            "heat::prandtl" => replay!(heat::prandtl_propagate, 3),
            "heat::nusselt" => replay!(heat::nusselt_propagate, 3),
            "heat::biot" => replay!(heat::biot_propagate, 3),
            "heat::peclet" => replay!(heat::peclet_propagate, 3),
            "convection::grashof" => replay!(convection::grashof_propagate, 5),
            "convection::rayleigh" => replay!(convection::rayleigh_propagate, 6),
            "convection::richardson" => replay!(convection::richardson_propagate, 5),
            "convection::eckert" => replay!(convection::eckert_propagate, 3),
            "heat::stanton" => replay!(heat::stanton_propagate, 4),
            "heat::fourier" => replay!(heat::fourier_propagate, 3),
            "heat::jakob" => replay!(heat::jakob_propagate, 3),
            "heat::stefan" => replay!(heat::stefan_propagate, 3),
            "heat::graetz" => replay!(heat::graetz_propagate, 4),
            "heat::boiling" => replay!(heat::boiling_propagate, 3),
            "mass::schmidt" => replay!(mass::schmidt_propagate, 2),
            "mass::sherwood" => replay!(mass::sherwood_propagate, 3),
            "mass::lewis" => replay!(mass::lewis_propagate, 2),
            "mass::mass_peclet" => replay!(mass::mass_peclet_propagate, 3),
            "mass::damkohler" => replay!(mass::damkohler_propagate, 3),
            "mass::thiele_modulus" => replay!(mass::thiele_modulus_propagate, 3),
            "mass::mass_stanton" => replay!(mass::mass_stanton_propagate, 2),
            "mass::mass_biot" => replay!(mass::mass_biot_propagate, 3),
            name => panic!("unexpected reference {name}"),
        };
        for (actual, expected) in gradient.into_iter().zip(expected) {
            close(actual, expected, tolerance);
        }
        close(output, deviation, tolerance);
        count += 1;
    }
    assert_eq!(count, 168);
}

// Reuse the same behavioral checks for each paired scalar API.
fn check_function<const N: usize>(
    plain: impl Fn([f64; N]) -> f64,
    measured: impl Fn([Measured<f64>; N]) -> ricemath_dimensional::uncertain::Uncertain<f64>,
    measured32: impl Fn([Measured<f32>; N]) -> ricemath_dimensional::uncertain::Uncertain<f32>,
    plain32: impl Fn([f32; N]) -> f32,
    propagate: impl Fn(
        [f64; N],
        [f64; N],
    ) -> Result<
        ricemath_dimensional::uncertain::Propagated<f64, N>,
        ricemath_dimensional::uncertain::UncertainError,
    >,
    names: [&str; N],
    limits: [char; N],
) {
    let values = [1.25; N];
    let exact = measured(values.map(Measured::exact));
    assert_eq!(plain(values).to_bits(), exact.value.to_bits());
    assert_eq!(exact.std_dev.to_bits(), 0);
    let output = measured(values.map(|v| Measured::new(v, 0.001).unwrap()));
    assert_eq!(plain(values).to_bits(), output.value.to_bits());
    let result32 = measured32([1.25_f32; N].map(|v| Measured::new(v, 0.001).unwrap()));
    assert_eq!(plain32([1.25; N]).to_bits(), result32.value.to_bits());
    assert_eq!(
        measured32([1.25; N].map(Measured::exact)).std_dev.to_bits(),
        0
    );
    let promoted = propagate(values, [f64::from(0.001_f32); N]).unwrap();
    assert_eq!(
        result32.std_dev.to_bits(),
        <f32 as ricemath_dimensional::Float>::from_f64(promoted.output.std_dev).to_bits()
    );
    for (i, (&name, &limit)) in names.iter().zip(&limits).enumerate() {
        if matches!(limit, 'P' | 'N') {
            let mut near = values;
            near[i] = 0.001;
            let mut deviations = [0.0; N];
            deviations[i] = 0.001;
            assert_eq!(
                propagate(near, deviations)
                    .unwrap()
                    .output
                    .warning
                    .unwrap()
                    .input,
                name
            );
            let mut bad = values;
            bad[i] = -1.0;
            assert!(matches!(
                propagate(bad, [0.0; N]),
                Err(ricemath_dimensional::uncertain::UncertainError::Plain(_))
            ));
        }
        if matches!(limit, 'N' | 'F') {
            let mut zero = values;
            zero[i] = 0.0;
            let result = propagate(zero, [0.0001; N]).unwrap();
            assert!(result.gradient.iter().all(|x| x.is_finite()));
            assert_eq!(plain(zero).to_bits(), result.output.value.to_bits());
        }
    }
}

#[test]
fn reynolds_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use flow::{reynolds, reynolds_propagate, reynolds_u};
    check_function(
        |v| reynolds(v[0], v[1], v[2], v[3]).unwrap(),
        |v| reynolds_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| reynolds_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| reynolds(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| reynolds_propagate(v, u, None),
        ["rho", "v", "l", "mu"],
        ['P', 'N', 'P', 'P'],
    );
}

#[test]
fn reynolds_kinematic_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use flow::{reynolds_kinematic, reynolds_kinematic_propagate, reynolds_kinematic_u};
    check_function(
        |v| reynolds_kinematic(v[0], v[1], v[2]).unwrap(),
        |v| reynolds_kinematic_u(v[0], v[1], v[2]).unwrap(),
        |v| reynolds_kinematic_u(v[0], v[1], v[2]).unwrap(),
        |v| reynolds_kinematic(v[0], v[1], v[2]).unwrap(),
        |v, u| reynolds_kinematic_propagate(v, u, None),
        ["v", "l", "nu"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn mach_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use flow::{mach, mach_propagate, mach_u};
    check_function(
        |v| mach(v[0], v[1]).unwrap(),
        |v| mach_u(v[0], v[1]).unwrap(),
        |v| mach_u(v[0], v[1]).unwrap(),
        |v| mach(v[0], v[1]).unwrap(),
        |v, u| mach_propagate(v, u, None),
        ["v", "c"],
        ['N', 'P'],
    );
}

#[test]
fn froude_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use flow::{froude, froude_propagate, froude_u};
    check_function(
        |v| froude(v[0], v[1], v[2]).unwrap(),
        |v| froude_u(v[0], v[1], v[2]).unwrap(),
        |v| froude_u(v[0], v[1], v[2]).unwrap(),
        |v| froude(v[0], v[1], v[2]).unwrap(),
        |v, u| froude_propagate(v, u, None),
        ["v", "g", "l"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn euler_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use flow::{euler, euler_propagate, euler_u};
    check_function(
        |v| euler(v[0], v[1], v[2]).unwrap(),
        |v| euler_u(v[0], v[1], v[2]).unwrap(),
        |v| euler_u(v[0], v[1], v[2]).unwrap(),
        |v| euler(v[0], v[1], v[2]).unwrap(),
        |v, u| euler_propagate(v, u, None),
        ["dp", "rho", "v"],
        ['F', 'P', 'P'],
    );
}

#[test]
fn strouhal_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{strouhal, strouhal_propagate, strouhal_u};
    check_function(
        |v| strouhal(v[0], v[1], v[2]).unwrap(),
        |v| strouhal_u(v[0], v[1], v[2]).unwrap(),
        |v| strouhal_u(v[0], v[1], v[2]).unwrap(),
        |v| strouhal(v[0], v[1], v[2]).unwrap(),
        |v, u| strouhal_propagate(v, u, None),
        ["f", "l", "v"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn knudsen_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{knudsen, knudsen_propagate, knudsen_u};
    check_function(
        |v| knudsen(v[0], v[1]).unwrap(),
        |v| knudsen_u(v[0], v[1]).unwrap(),
        |v| knudsen_u(v[0], v[1]).unwrap(),
        |v| knudsen(v[0], v[1]).unwrap(),
        |v, u| knudsen_propagate(v, u, None),
        ["lambda", "l"],
        ['P', 'P'],
    );
}

#[test]
fn weber_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{weber, weber_propagate, weber_u};
    check_function(
        |v| weber(v[0], v[1], v[2], v[3]).unwrap(),
        |v| weber_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| weber_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| weber(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| weber_propagate(v, u, None),
        ["rho", "v", "l", "sigma"],
        ['P', 'N', 'P', 'P'],
    );
}

#[test]
fn capillary_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{capillary, capillary_propagate, capillary_u};
    check_function(
        |v| capillary(v[0], v[1], v[2]).unwrap(),
        |v| capillary_u(v[0], v[1], v[2]).unwrap(),
        |v| capillary_u(v[0], v[1], v[2]).unwrap(),
        |v| capillary(v[0], v[1], v[2]).unwrap(),
        |v, u| capillary_propagate(v, u, None),
        ["mu", "v", "sigma"],
        ['P', 'N', 'P'],
    );
}

#[test]
fn bond_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{bond, bond_propagate, bond_u};
    check_function(
        |v| bond(v[0], v[1], v[2], v[3]).unwrap(),
        |v| bond_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| bond_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| bond(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| bond_propagate(v, u, None),
        ["drho", "g", "l", "sigma"],
        ['F', 'P', 'P', 'P'],
    );
}

#[test]
fn grashof_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use convection::{grashof, grashof_propagate, grashof_u};
    check_function(
        |v| grashof(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| grashof_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| grashof_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| grashof(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v, u| grashof_propagate(v, u, None),
        ["g", "beta", "dt", "l", "nu"],
        ['P', 'F', 'F', 'P', 'P'],
    );
}

#[test]
fn rayleigh_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use convection::{rayleigh, rayleigh_propagate, rayleigh_u};
    check_function(
        |v| rayleigh(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap(),
        |v| rayleigh_u(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap(),
        |v| rayleigh_u(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap(),
        |v| rayleigh(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap(),
        |v, u| rayleigh_propagate(v, u, None),
        ["g", "beta", "dt", "l", "nu", "alpha"],
        ['P', 'F', 'F', 'P', 'P', 'P'],
    );
}

#[test]
fn richardson_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use convection::{richardson, richardson_propagate, richardson_u};
    check_function(
        |v| richardson(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| richardson_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| richardson_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| richardson(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v, u| richardson_propagate(v, u, None),
        ["g", "beta", "dt", "l", "v"],
        ['P', 'F', 'F', 'P', 'P'],
    );
}

#[test]
fn eckert_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use convection::{eckert, eckert_propagate, eckert_u};
    check_function(
        |v| eckert(v[0], v[1], v[2]).unwrap(),
        |v| eckert_u(v[0], v[1], v[2]).unwrap(),
        |v| eckert_u(v[0], v[1], v[2]).unwrap(),
        |v| eckert(v[0], v[1], v[2]).unwrap(),
        |v, u| eckert_propagate(v, u, None),
        ["v", "cp", "dt"],
        ['N', 'P', 'Z'],
    );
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
        assert_eq!(
            eckert_u(
                Measured::exact(1.0),
                Measured::exact(1.0),
                Measured::exact(dt)
            )
            .unwrap()
            .std_dev,
            0.0
        );
    }
}

#[test]
fn extreme_scaling_and_exact_input_derivatives() {
    let result = flow::reynolds_propagate([1e200_f64, 1e-200, 1.0, 1.0], [0.0; 4], None).unwrap();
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
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(*state >> 32).unwrap()) / 4_294_967_296.0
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
            forces::bond(x, 3.0, z, 5.0).unwrap(),
            convection::grashof(1.0, x, 3.0, z, 5.0).unwrap(),
            forces::weber(1.0, x, z, 5.0).unwrap(),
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
        forces::bond_propagate([2.0, 3.0, 4.0, 5.0], [0.0002, 0.0, 0.0004, 0.0], None)
            .unwrap()
            .output
            .std_dev,
        convection::grashof_propagate(
            [1.0, 2.0, 3.0, 4.0, 5.0],
            [0.0, 0.0002, 0.0, 0.0004, 0.0],
            None,
        )
        .unwrap()
        .output
        .std_dev,
        forces::weber_propagate([1.0, 2.0, 4.0, 5.0], [0.0, 0.0002, 0.0004, 0.0], None)
            .unwrap()
            .output
            .std_dev,
    ];
    for ((sum, square), expected) in sums.into_iter().zip(squares).zip(expected) {
        let deviation = libm::sqrt((square - sum * sum / 40000.0) / 39999.0);
        close(deviation, expected, 0.02);
        assert!(
            expected >= 0.99 * deviation,
            "linear uncertainty below Monte Carlo: {expected} < {deviation}"
        );
    }
}

#[test]
fn zero_speed_froude_has_a_finite_one_sided_slope() {
    let result = flow::froude_propagate([0.0_f64, 4.0, 9.0], [0.01, 0.0, 0.0], None).unwrap();
    close(result.gradient[0], 1.0 / 6.0, 1e-14);
    close(result.output.std_dev, 0.01 / 6.0, 1e-14);
    assert_eq!(result.output.warning.unwrap().input, "v");
}

#[test]
fn f32_widens_slope_before_weighting_uncertainty() {
    let result = flow::mach_u(
        Measured::new(1e-30_f32, 1e-40).unwrap(),
        Measured::exact(1e-39),
    )
    .unwrap();
    assert!(result.std_dev.is_finite());
    assert!(result.std_dev > 0.09 && result.std_dev < 0.11);
    assert!(flow::mach_propagate([1e-30_f32, 1e-39], [1e-40, 0.0], None).is_err());
}

#[test]
fn smooth_representation_seams_from_both_sides() {
    // Given both sides of a binary scaling seam, when linked inputs vary, then the complete gradient remains continuous.
    for value in [2.0_f64 - 1e-6, 2.0 + 1e-6] {
        for deviations in [[0.001, 0.0], [0.001, 0.002]] {
            for correlation in [None, Some([[1.0, 1.0], [1.0, 1.0]])] {
                let result = flow::mach_propagate([value, 4.0], deviations, correlation).unwrap();
                close(result.gradient[0], 0.25, 1e-14);
                close(result.gradient[1], -value / 16.0, 1e-14);
                assert!(result.output.warning.is_none());
            }
        }
    }
}

#[test]
fn archimedes_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{archimedes, archimedes_propagate, archimedes_u};
    check_function(
        |v| archimedes(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| archimedes_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| archimedes_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| archimedes(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v, u| archimedes_propagate(v, u, None),
        ["rho", "drho", "g", "l", "mu"],
        ['P', 'F', 'P', 'P', 'P'],
    );
}

#[test]
fn galilei_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{galilei, galilei_propagate, galilei_u};
    check_function(
        |v| galilei(v[0], v[1], v[2]).unwrap(),
        |v| galilei_u(v[0], v[1], v[2]).unwrap(),
        |v| galilei_u(v[0], v[1], v[2]).unwrap(),
        |v| galilei(v[0], v[1], v[2]).unwrap(),
        |v, u| galilei_propagate(v, u, None),
        ["g", "l", "nu"],
        ['P', 'P', 'P'],
    );
}

#[test]
fn morton_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{morton, morton_propagate, morton_u};
    check_function(
        |v| morton(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| morton_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| morton_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| morton(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v, u| morton_propagate(v, u, None),
        ["g", "mu", "drho", "rho", "sigma"],
        ['P', 'N', 'F', 'P', 'P'],
    );
}

#[test]
fn ohnesorge_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{ohnesorge, ohnesorge_propagate, ohnesorge_u};
    check_function(
        |v| ohnesorge(v[0], v[1], v[2], v[3]).unwrap(),
        |v| ohnesorge_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| ohnesorge_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| ohnesorge(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| ohnesorge_propagate(v, u, None),
        ["mu", "rho", "sigma", "l"],
        ['N', 'P', 'P', 'P'],
    );
}

#[test]
fn dean_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{dean, dean_propagate, dean_u};
    check_function(
        |v| dean(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| dean_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| dean_u(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v| dean(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        |v, u| dean_propagate(v, u, None),
        ["rho", "v", "d", "mu", "dc"],
        ['P', 'N', 'P', 'P', 'P'],
    );
}

#[test]
fn rossby_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{rossby, rossby_propagate, rossby_u};
    check_function(
        |v| rossby(v[0], v[1], v[2]).unwrap(),
        |v| rossby_u(v[0], v[1], v[2]).unwrap(),
        |v| rossby_u(v[0], v[1], v[2]).unwrap(),
        |v| rossby(v[0], v[1], v[2]).unwrap(),
        |v, u| rossby_propagate(v, u, None),
        ["v", "f", "l"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn ekman_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{ekman, ekman_propagate, ekman_u};
    check_function(
        |v| ekman(v[0], v[1], v[2]).unwrap(),
        |v| ekman_u(v[0], v[1], v[2]).unwrap(),
        |v| ekman_u(v[0], v[1], v[2]).unwrap(),
        |v| ekman(v[0], v[1], v[2]).unwrap(),
        |v, u| ekman_propagate(v, u, None),
        ["nu", "f", "l"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn cauchy_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{cauchy, cauchy_propagate, cauchy_u};
    check_function(
        |v| cauchy(v[0], v[1], v[2]).unwrap(),
        |v| cauchy_u(v[0], v[1], v[2]).unwrap(),
        |v| cauchy_u(v[0], v[1], v[2]).unwrap(),
        |v| cauchy(v[0], v[1], v[2]).unwrap(),
        |v, u| cauchy_propagate(v, u, None),
        ["rho", "v", "k_bulk"],
        ['P', 'N', 'P'],
    );
}

#[test]
fn stokes_number_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{stokes_number, stokes_number_propagate, stokes_number_u};
    check_function(
        |v| stokes_number(v[0], v[1], v[2]).unwrap(),
        |v| stokes_number_u(v[0], v[1], v[2]).unwrap(),
        |v| stokes_number_u(v[0], v[1], v[2]).unwrap(),
        |v| stokes_number(v[0], v[1], v[2]).unwrap(),
        |v, u| stokes_number_propagate(v, u, None),
        ["tau", "v", "l"],
        ['N', 'N', 'P'],
    );
}

#[test]
fn hartmann_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use forces::{hartmann, hartmann_propagate, hartmann_u};
    check_function(
        |v| hartmann(v[0], v[1], v[2], v[3]).unwrap(),
        |v| hartmann_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| hartmann_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| hartmann(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| hartmann_propagate(v, u, None),
        ["b", "l", "sigma_e", "mu"],
        ['N', 'P', 'P', 'P'],
    );
}

#[test]
fn prandtl_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{prandtl, prandtl_propagate, prandtl_u};
    check_function(
        |v| prandtl(v[0], v[1], v[2]).unwrap(),
        |v| prandtl_u(v[0], v[1], v[2]).unwrap(),
        |v| prandtl_u(v[0], v[1], v[2]).unwrap(),
        |v| prandtl(v[0], v[1], v[2]).unwrap(),
        |v, u| prandtl_propagate(v, u, None),
        ["cp", "mu", "k"],
        ['P', 'P', 'P'],
    );
}

#[test]
fn nusselt_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{nusselt, nusselt_propagate, nusselt_u};
    check_function(
        |v| nusselt(v[0], v[1], v[2]).unwrap(),
        |v| nusselt_u(v[0], v[1], v[2]).unwrap(),
        |v| nusselt_u(v[0], v[1], v[2]).unwrap(),
        |v| nusselt(v[0], v[1], v[2]).unwrap(),
        |v, u| nusselt_propagate(v, u, None),
        ["h", "l", "k"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn biot_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{biot, biot_propagate, biot_u};
    check_function(
        |v| biot(v[0], v[1], v[2]).unwrap(),
        |v| biot_u(v[0], v[1], v[2]).unwrap(),
        |v| biot_u(v[0], v[1], v[2]).unwrap(),
        |v| biot(v[0], v[1], v[2]).unwrap(),
        |v, u| biot_propagate(v, u, None),
        ["h", "l", "k"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn peclet_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{peclet, peclet_propagate, peclet_u};
    check_function(
        |v| peclet(v[0], v[1], v[2]).unwrap(),
        |v| peclet_u(v[0], v[1], v[2]).unwrap(),
        |v| peclet_u(v[0], v[1], v[2]).unwrap(),
        |v| peclet(v[0], v[1], v[2]).unwrap(),
        |v, u| peclet_propagate(v, u, None),
        ["v", "l", "alpha"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn hartmann_zero_conductivity_has_no_slope() {
    // Given sigma_e = 0 (vertical tangent), when it has a deviation, then the output is unavailable and names sigma_e.
    use forces::{hartmann_propagate, hartmann_u};
    let exact = hartmann_u(
        Measured::exact(1.0_f64),
        Measured::exact(2.0),
        Measured::exact(0.0),
        Measured::exact(3.0),
    )
    .unwrap();
    assert_eq!(exact.value.to_bits(), 0);
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = hartmann_u(
        Measured::exact(1.0_f64),
        Measured::exact(2.0),
        Measured::new(0.0, 0.1).unwrap(),
        Measured::exact(3.0),
    );
    assert!(matches!(uncertain, Err(e) if e.to_string().contains("sigma_e")));
    assert!(hartmann_propagate([1.0_f64, 2.0, 0.0, 3.0], [0.0; 4], None).is_err());
}

#[test]
fn stanton_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{stanton, stanton_propagate, stanton_u};
    check_function(
        |v| stanton(v[0], v[1], v[2], v[3]).unwrap(),
        |v| stanton_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| stanton_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| stanton(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| stanton_propagate(v, u, None),
        ["h", "rho", "v", "cp"],
        ['N', 'P', 'P', 'P'],
    );
}

#[test]
fn fourier_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{fourier, fourier_propagate, fourier_u};
    check_function(
        |v| fourier(v[0], v[1], v[2]).unwrap(),
        |v| fourier_u(v[0], v[1], v[2]).unwrap(),
        |v| fourier_u(v[0], v[1], v[2]).unwrap(),
        |v| fourier(v[0], v[1], v[2]).unwrap(),
        |v, u| fourier_propagate(v, u, None),
        ["alpha", "t", "l"],
        ['P', 'N', 'P'],
    );
}

#[test]
fn jakob_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{jakob, jakob_propagate, jakob_u};
    check_function(
        |v| jakob(v[0], v[1], v[2]).unwrap(),
        |v| jakob_u(v[0], v[1], v[2]).unwrap(),
        |v| jakob_u(v[0], v[1], v[2]).unwrap(),
        |v| jakob(v[0], v[1], v[2]).unwrap(),
        |v, u| jakob_propagate(v, u, None),
        ["cp", "dt", "h_fg"],
        ['P', 'F', 'P'],
    );
}

#[test]
fn stefan_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{stefan, stefan_propagate, stefan_u};
    check_function(
        |v| stefan(v[0], v[1], v[2]).unwrap(),
        |v| stefan_u(v[0], v[1], v[2]).unwrap(),
        |v| stefan_u(v[0], v[1], v[2]).unwrap(),
        |v| stefan(v[0], v[1], v[2]).unwrap(),
        |v, u| stefan_propagate(v, u, None),
        ["cp", "dt", "l_f"],
        ['P', 'F', 'P'],
    );
}

#[test]
fn graetz_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{graetz, graetz_propagate, graetz_u};
    check_function(
        |v| graetz(v[0], v[1], v[2], v[3]).unwrap(),
        |v| graetz_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| graetz_u(v[0], v[1], v[2], v[3]).unwrap(),
        |v| graetz(v[0], v[1], v[2], v[3]).unwrap(),
        |v, u| graetz_propagate(v, u, None),
        ["v", "d", "x", "alpha"],
        ['N', 'P', 'P', 'P'],
    );
}

#[test]
fn boiling_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use heat::{boiling, boiling_propagate, boiling_u};
    check_function(
        |v| boiling(v[0], v[1], v[2]).unwrap(),
        |v| boiling_u(v[0], v[1], v[2]).unwrap(),
        |v| boiling_u(v[0], v[1], v[2]).unwrap(),
        |v| boiling(v[0], v[1], v[2]).unwrap(),
        |v, u| boiling_propagate(v, u, None),
        ["q", "mass_flux", "h_fg"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn schmidt_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{schmidt, schmidt_propagate, schmidt_u};
    check_function(
        |v| schmidt(v[0], v[1]).unwrap(),
        |v| schmidt_u(v[0], v[1]).unwrap(),
        |v| schmidt_u(v[0], v[1]).unwrap(),
        |v| schmidt(v[0], v[1]).unwrap(),
        |v, u| schmidt_propagate(v, u, None),
        ["nu", "d"],
        ['P', 'P'],
    );
}

#[test]
fn sherwood_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{sherwood, sherwood_propagate, sherwood_u};
    check_function(
        |v| sherwood(v[0], v[1], v[2]).unwrap(),
        |v| sherwood_u(v[0], v[1], v[2]).unwrap(),
        |v| sherwood_u(v[0], v[1], v[2]).unwrap(),
        |v| sherwood(v[0], v[1], v[2]).unwrap(),
        |v, u| sherwood_propagate(v, u, None),
        ["hm", "l", "d"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn lewis_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{lewis, lewis_propagate, lewis_u};
    check_function(
        |v| lewis(v[0], v[1]).unwrap(),
        |v| lewis_u(v[0], v[1]).unwrap(),
        |v| lewis_u(v[0], v[1]).unwrap(),
        |v| lewis(v[0], v[1]).unwrap(),
        |v, u| lewis_propagate(v, u, None),
        ["alpha", "d"],
        ['P', 'P'],
    );
}

#[test]
fn mass_peclet_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{mass_peclet, mass_peclet_propagate, mass_peclet_u};
    check_function(
        |v| mass_peclet(v[0], v[1], v[2]).unwrap(),
        |v| mass_peclet_u(v[0], v[1], v[2]).unwrap(),
        |v| mass_peclet_u(v[0], v[1], v[2]).unwrap(),
        |v| mass_peclet(v[0], v[1], v[2]).unwrap(),
        |v, u| mass_peclet_propagate(v, u, None),
        ["v", "l", "d"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn damkohler_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{damkohler, damkohler_propagate, damkohler_u};
    check_function(
        |v| damkohler(v[0], v[1], v[2]).unwrap(),
        |v| damkohler_u(v[0], v[1], v[2]).unwrap(),
        |v| damkohler_u(v[0], v[1], v[2]).unwrap(),
        |v| damkohler(v[0], v[1], v[2]).unwrap(),
        |v, u| damkohler_propagate(v, u, None),
        ["k", "l", "v"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn thiele_modulus_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{thiele_modulus, thiele_modulus_propagate, thiele_modulus_u};
    check_function(
        |v| thiele_modulus(v[0], v[1], v[2]).unwrap(),
        |v| thiele_modulus_u(v[0], v[1], v[2]).unwrap(),
        |v| thiele_modulus_u(v[0], v[1], v[2]).unwrap(),
        |v| thiele_modulus(v[0], v[1], v[2]).unwrap(),
        |v, u| thiele_modulus_propagate(v, u, None),
        ["l", "k", "d"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn mass_stanton_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{mass_stanton, mass_stanton_propagate, mass_stanton_u};
    check_function(
        |v| mass_stanton(v[0], v[1]).unwrap(),
        |v| mass_stanton_u(v[0], v[1]).unwrap(),
        |v| mass_stanton_u(v[0], v[1]).unwrap(),
        |v| mass_stanton(v[0], v[1]).unwrap(),
        |v, u| mass_stanton_propagate(v, u, None),
        ["hm", "v"],
        ['N', 'P'],
    );
}

#[test]
fn mass_biot_bits_exact_limits_and_zero_slopes() {
    // Given both float APIs and every limit, when called, then plain bits and domain behavior are preserved.
    use mass::{mass_biot, mass_biot_propagate, mass_biot_u};
    check_function(
        |v| mass_biot(v[0], v[1], v[2]).unwrap(),
        |v| mass_biot_u(v[0], v[1], v[2]).unwrap(),
        |v| mass_biot_u(v[0], v[1], v[2]).unwrap(),
        |v| mass_biot(v[0], v[1], v[2]).unwrap(),
        |v, u| mass_biot_propagate(v, u, None),
        ["hm", "l", "d"],
        ['N', 'P', 'P'],
    );
}

#[test]
fn thiele_zero_rate_has_no_slope() {
    // Given k = 0 (vertical tangent), when k has a deviation, then the output is unavailable and names k.
    use mass::{thiele_modulus_propagate, thiele_modulus_u};
    let exact = thiele_modulus_u(
        Measured::exact(1.0_f64),
        Measured::exact(0.0),
        Measured::exact(3.0),
    )
    .unwrap();
    assert_eq!(exact.value.to_bits(), 0);
    assert_eq!(exact.std_dev.to_bits(), 0);
    let uncertain = thiele_modulus_u(
        Measured::exact(1.0_f64),
        Measured::new(0.0, 0.1).unwrap(),
        Measured::exact(3.0),
    );
    assert!(matches!(uncertain, Err(e) if e.to_string().contains('k')));
    assert!(thiele_modulus_propagate([1.0_f64, 0.0, 3.0], [0.0; 3], None).is_err());
}

#[test]
fn signed_temperature_difference_crosses_zero_smoothly() {
    // Given dt = 0 with a deviation, when jakob_u runs, then the slope is finite and no warning is given.
    let result = heat::jakob_u(
        Measured::exact(2.0_f64),
        Measured::new(0.0, 0.5).unwrap(),
        Measured::exact(4.0),
    )
    .unwrap();
    assert_eq!(result.value.to_bits(), 0);
    assert!((result.std_dev - 0.25).abs() < 1e-15);
    assert!(result.warning.is_none());
}
