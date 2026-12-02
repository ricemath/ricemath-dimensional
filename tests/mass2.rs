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
fn replay<T: Float>(file: &str) {
    let text = std::fs::read_to_string(format!("tests/data/{file}")).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
    );
    let mut last = std::collections::HashMap::new();
    let mut counts = std::collections::HashMap::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, args, error, oracle, scale, k, x, mono, group] = fields.as_slice() else {
            panic!("bad row: {line}");
        };
        let count = counts.entry(*name).or_insert((0, 0));
        count.0 += 1;
        count.1 += usize::from(*x != "-");
        let number = |s: &str| s.parse::<f64>().unwrap();
        let a: Vec<T> = args.split(',').map(|v| T::from_f64(number(v))).collect();
        let result = call(name, &a);
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {result:?}"
            );
        } else if *error == "NoValue" {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{line}");
        } else {
            assert_eq!(*error, "-");
            let y = result.unwrap().to_f64();
            let o: f64 = number(oracle);
            let bound =
                number(k) * (T::EPSILON.to_f64() * number(scale) + T::MIN_POSITIVE.to_f64());
            assert!((y - o).abs() <= bound, "{line}: {y}");
            if *x != "-" {
                let x: f64 = number(x);
                assert!((y - x).abs() <= bound + (x - o).abs(), "{line}: route X");
            }
            if *mono == "up" {
                if let Some(previous) = last.insert((*name, *group), y) {
                    assert!(y > previous, "{line}: route P");
                }
            }
        }
    }
    assert_eq!(counts.len(), 4);
    assert!(
        counts
            .iter()
            .all(|(&name, &count)| count == (if name == "mass_stanton" { 9 } else { 10 }, 3))
    );
}
fn properties<T: Float>() {
    let one = T::ONE;
    let two = T::TWO;
    let four = T::from_f64(4.0);
    let bits = |r: Result<T, Error>| r.unwrap().to_f64().to_bits();
    for (name, a) in [
        ("damkohler", vec![T::ZERO, one, one]),
        ("thiele_modulus", vec![T::ZERO, one, one]),
        ("thiele_modulus", vec![one, T::ZERO, one]),
        ("mass_stanton", vec![T::ZERO, one]),
        ("mass_biot", vec![T::ZERO, one, one]),
    ] {
        assert_eq!(bits(call(name, &a)), 0.0_f64.to_bits());
    }
    for a in [1.25, 2.5, 0.125] {
        let a = T::from_f64(a);
        let phi = thiele_modulus(a, a, one).unwrap();
        assert_eq!(bits(thiele_modulus(two * a, a, one)), bits(Ok(two * phi)));
        assert_eq!(bits(thiele_modulus(a, four * a, one)), bits(Ok(two * phi)));
        let da = damkohler(a, a, two).unwrap();
        assert_eq!(bits(damkohler(a, four * a, two)), bits(Ok(four * da)));
        assert_eq!(bits(mass_biot(a, a, two)), bits(sherwood(a, a, two)));
    }
}
#[test]
fn generated_f64_routes() {
    replay::<f64>("mass2.tsv");
    properties::<f64>();
}
#[test]
fn generated_f32_routes() {
    replay::<f32>("mass2_f32.tsv");
    properties::<f32>();
}
