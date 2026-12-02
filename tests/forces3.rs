//! Given generated rows, when the rotation and field numbers run, then routes O, X and P agree.
use ricemath_dimensional::forces::{cauchy, ekman, hartmann, rossby, stokes_number};
use ricemath_dimensional::{Error, Float};
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match (name, a) {
        ("rossby", &[v, f, l]) => rossby(v, f, l),
        ("ekman", &[n, f, l]) => ekman(n, f, l),
        ("cauchy", &[r, v, k]) => cauchy(r, v, k),
        ("stokes_number", &[t, v, l]) => stokes_number(t, v, l),
        ("hartmann", &[b, l, s, m]) => hartmann(b, l, s, m),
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
    let two = T::from_f64(2.0);
    let four = T::from_f64(4.0);
    for (name, mut a, zero) in [
        ("rossby", vec![one; 3], 0),
        ("ekman", vec![one; 3], 0),
        ("cauchy", vec![one; 3], 1),
        ("stokes_number", vec![one; 3], 0),
        ("hartmann", vec![one; 4], 0),
    ] {
        a[zero] = T::ZERO;
        assert!(call(name, &a).unwrap().abs() <= T::ZERO, "{name}");
    }
    let e1 = ekman(T::from_f64(3.0), one, one).unwrap().to_f64();
    let e2 = ekman(T::from_f64(3.0), one, two).unwrap().to_f64();
    assert_eq!((e1 / 4.0).to_bits(), e2.to_bits());
    let h1 = hartmann(one, one, one, one).unwrap().to_f64();
    assert_eq!(
        hartmann(one, two, one, one).unwrap().to_f64().to_bits(),
        (2.0 * h1).to_bits()
    );
    assert_eq!(
        hartmann(one, one, four, one).unwrap().to_f64().to_bits(),
        (2.0 * h1).to_bits()
    );
    let (v, f, l) = (T::from_f64(1.5), T::from_f64(0.75), T::from_f64(1.25));
    let ro = rossby(v, f, l).unwrap().to_f64();
    let ek = ekman(v * l, f, l).unwrap().to_f64();
    assert!((ro - ek).abs() <= 1e-5 * ro);
}
#[test]
fn generated_f64_routes() {
    replay::<f64>("forces3.tsv");
    properties::<f64>();
}
#[test]
fn generated_f32_routes() {
    replay::<f32>("forces3_f32.tsv");
    properties::<f32>();
}
