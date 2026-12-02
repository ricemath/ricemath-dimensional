//! Given generated rows, when the new force numbers run, then routes O, X and P agree.
use ricemath_dimensional::forces::{archimedes, dean, galilei, morton, ohnesorge};
use ricemath_dimensional::{Error, Float};
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match (name, a) {
        ("archimedes", &[r, dr, g, l, m]) => archimedes(r, dr, g, l, m),
        ("galilei", &[g, l, n]) => galilei(g, l, n),
        ("morton", &[g, m, dr, r, s]) => morton(g, m, dr, r, s),
        ("ohnesorge", &[m, r, s, l]) => ohnesorge(m, r, s, l),
        ("dean", &[r, v, d, m, dc]) => dean(r, v, d, m, dc),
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
    assert_eq!(counts.len(), 5);
    assert!(counts.values().all(|&(n, x)| n == 8 && x >= 2));
}
fn properties<T: Float>() {
    let one = T::ONE;
    let ga = galilei(one, T::from_f64(4.0), one).unwrap().to_f64();
    assert_eq!(ga.to_bits(), 64.0_f64.to_bits());
    for (name, a, zero) in [
        ("archimedes", vec![one; 5], 1),
        ("morton", vec![one; 5], 1),
        ("ohnesorge", vec![one; 4], 0),
        ("dean", vec![one; 5], 1),
    ] {
        let mut a = a;
        a[zero] = T::ZERO;
        assert!(call(name, &a).unwrap().abs() <= T::ZERO);
    }
    assert!(archimedes(one, -one, one, one, one).unwrap() < T::ZERO);
    assert!(morton(one, one, -one, one, one).unwrap() < T::ZERO);
}
#[test]
fn generated_f64_routes() {
    replay::<f64>("forces2.tsv");
    properties::<f64>();
}
#[test]
fn generated_f32_routes() {
    replay::<f32>("forces2_f32.tsv");
    properties::<f32>();
}
