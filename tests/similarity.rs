//! Given generated groups, when evaluated or scaled, then routes O, X and P agree.
use ricemath_dimensional::pi::{pi_value, prototype_value};
use ricemath_dimensional::{Error, Float, Rational, flow};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let mut args = f[1].split(',');
        let n: usize = args.next().unwrap().parse().unwrap();
        let group: Vec<_> = args
            .by_ref()
            .take(n)
            .map(|s| Rational::new(s.parse().unwrap(), 2).unwrap())
            .collect();
        let mut values = || {
            args.by_ref()
                .take(n)
                .map(|s| T::from_f64(s.parse().unwrap()))
                .collect::<Vec<_>>()
        };
        let model = values();
        let result = if f[0] == "pi_value" {
            counts[0] += 1;
            pi_value(&group, &model)
        } else {
            counts[1] += 1;
            let prototype = values();
            prototype_value(
                &group,
                &model,
                &prototype,
                args.next().unwrap().parse().unwrap(),
            )
        };
        if let Some(want) = f[2].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {result:?}"
            );
        } else if f[2] == "NoValue" {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{line}");
        } else {
            assert_eq!(f[2], "-");
            let y = result.unwrap().to_f64();
            let number = |i: usize| f[i].parse::<f64>().unwrap();
            let bound = number(5) * (T::EPSILON.to_f64() * number(4) + T::MIN_POSITIVE.to_f64());
            assert!((y - number(3)).abs() <= bound, "{line}: {y}");
            if f[6] != "-" {
                assert!(
                    (y - number(6)).abs() <= bound + (number(6) - number(3)).abs(),
                    "route X: {line}"
                );
            }
        }
    }
    assert_eq!(counts, [15, 15]);
}
fn properties<T: Float>() {
    let r = Rational::from_int;
    let a = [
        T::from_f64(1.25),
        T::from_f64(2.5),
        T::from_f64(4.0),
        T::from_f64(0.5),
    ];
    let group = [r(1), r(1), r(1), r(-1)];
    let close = |x: T, y: T| assert!((x - y).abs() <= T::from_f64(64.0) * T::EPSILON * y.abs());
    close(pi_value(&[r(0); 4], &a).unwrap(), T::ONE);
    close(
        pi_value(&group, &a).unwrap(),
        flow::reynolds(a[0], a[1], a[2], a[3]).unwrap(),
    );
    for unknown in 0..4 {
        let mut p = [T::from_f64(2.0); 4];
        p[unknown] = prototype_value(&group, &a, &p, unknown).unwrap();
        close(pi_value(&group, &p).unwrap(), pi_value(&group, &a).unwrap());
        close(
            prototype_value(&group, &a, &a, unknown).unwrap(),
            a[unknown],
        );
    }
}
#[test]
fn generated_routes_and_properties() {
    replay::<f64>(include_str!("data/similarity.tsv"));
    replay::<f32>(include_str!("data/similarity_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}
#[test]
fn validation_order_and_rational_limits() {
    let r = Rational::from_int;
    let bad = |result, want| {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == want))
    };
    for group in [
        vec![],
        vec![r(0); 17],
        vec![Rational::new(1, 3).unwrap()],
        vec![r(i64::MIN)],
        vec![r(i64::MAX)],
    ] {
        bad(pi_value(&group, &[f64::NAN]), "group");
    }
    bad(pi_value(&[r(1)], &[] as &[f64]), "values");
    bad(prototype_value(&[r(1)], &[], &[], 5), "model");
    bad(prototype_value(&[r(1)], &[1.0], &[], 5), "prototype");
    bad(
        prototype_value(&[r(1)], &[1.0], &[f64::NAN], 0),
        "prototype",
    );
    for value in [0.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        bad(pi_value(&[r(0)], &[value]), "values");
    }
}
