//! Replay and property tests for dimension notation (routes O, X and P).

mod common;

use common::Out;
use ricemath_dimensional::notation::{format_dimension, parse_dimension};
use ricemath_dimensional::{Dimension, Error};

#[test]
fn replay_format_dimension() {
    let report = common::replay::<f64, _>("format_dimension", |_, s| {
        let v = common::ints(s);
        let mut d = Dimension::DIMENSIONLESS;
        for (slot, &e) in d.exponents.iter_mut().zip(&v) {
            *slot = i32::try_from(e).unwrap();
        }
        let len = usize::try_from(v[7]).unwrap();
        let mut buf = vec![0_u8; len];
        format_dimension(d, &mut buf).map(|t| Out::Text(t.to_string()))
    });
    assert_eq!(report.counts(), (30, 10, 0));
}

#[test]
fn replay_parse_dimension() {
    let report = common::replay::<f64, _>("parse_dimension", |_, s| {
        parse_dimension(s).map(|d| Out::Text(common::join(&d.exponents)))
    });
    assert_eq!(report.counts(), (37, 13, 0));
}

fn dimensions() -> [Dimension; 27] {
    [
        Dimension::DIMENSIONLESS,
        Dimension::MASS,
        Dimension::LENGTH,
        Dimension::TIME,
        Dimension::CURRENT,
        Dimension::TEMPERATURE,
        Dimension::AMOUNT,
        Dimension::LUMINOUS_INTENSITY,
        Dimension::AREA,
        Dimension::VOLUME,
        Dimension::FREQUENCY,
        Dimension::SPEED,
        Dimension::ACCELERATION,
        Dimension::FORCE,
        Dimension::PRESSURE,
        Dimension::ENERGY,
        Dimension::POWER,
        Dimension::DENSITY,
        Dimension::DYNAMIC_VISCOSITY,
        Dimension::DIFFUSIVITY,
        Dimension::SURFACE_TENSION,
        Dimension::SPECIFIC_HEAT,
        Dimension::THERMAL_CONDUCTIVITY,
        Dimension::HEAT_TRANSFER_COEFFICIENT,
        Dimension::EXPANSION_COEFFICIENT,
        Dimension {
            exponents: [i32::MAX, i32::MIN, 0, 1, -1, 7, -7],
        },
        Dimension {
            exponents: [i32::MIN; 7],
        },
    ]
}

#[test]
fn round_trip_and_buffer_boundaries() {
    for d in dimensions() {
        let mut buf = [0_u8; 100];
        let text = format_dimension(d, &mut buf).unwrap();
        assert_eq!(parse_dimension(text), Ok(d));
        let len = text.len();
        let mut exact = vec![0_u8; len];
        assert_eq!(format_dimension(d, &mut exact), Ok(text));
        let mut short = vec![0_u8; len - 1];
        assert!(matches!(
            format_dimension(d, &mut short),
            Err(Error::InvalidInput {
                name: "buf",
                reason: "is too short for the text"
            })
        ));
    }
}

#[test]
fn separators_and_temperature_aliases() {
    for text in [
        "M*L^-1*T^-2",
        "M L^-1 T^-2",
        "  M  L^-1 T^-2 ",
        "·* M··L^-1* T^-2 ·",
    ] {
        assert_eq!(parse_dimension(text), Ok(Dimension::PRESSURE));
    }
    for text in ["Theta", "Θ"] {
        assert_eq!(parse_dimension(text), Ok(Dimension::TEMPERATURE));
    }
    assert_eq!(
        parse_dimension("Theta^+01 Θ^-1"),
        Ok(Dimension::DIMENSIONLESS)
    );
    assert_eq!(parse_dimension("L L L"), Ok(Dimension::VOLUME));
    assert_eq!(parse_dimension("I^-1 I"), Ok(Dimension::DIMENSIONLESS));
}

#[test]
fn invalid_grammar_and_checked_sums() {
    for text in [
        "",
        " *· ",
        "1 M",
        "M 1",
        "1 1",
        "M\tL",
        "M/L",
        "M.L",
        "m",
        "θ",
        "M^",
        "M^+",
        "M^--1",
        "M^１",
        "M^1^2",
        "M^2147483648",
        "M^-2147483649",
    ] {
        assert!(
            matches!(
                parse_dimension(text),
                Err(Error::InvalidInput { name: "text", .. })
            ),
            "{text:?}"
        );
    }
    for text in ["M^2147483647 M", "M^-2147483648 M^-1"] {
        assert!(matches!(parse_dimension(text), Err(Error::NoValue { .. })));
    }
}
