//! Routes O, X and P for the additional heat numbers.
mod common;
use ricemath_dimensional::heat::{boiling, graetz, jakob, stefan};
use ricemath_dimensional::{Error, Float};

fn value<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "jakob" => jakob(a[0], a[1], a[2]),
        "stefan" => stefan(a[0], a[1], a[2]),
        "graetz" => graetz(a[0], a[1], a[2], a[3]),
        "boiling" => boiling(a[0], a[1], a[2]),
        _ => panic!("unknown function"),
    }
}

#[test]
fn definitions() {
    assert_eq!(
        jakob(2.0_f64, 3.0, 4.0).unwrap().to_bits(),
        1.5_f64.to_bits()
    );
    assert_eq!(
        stefan(2.0_f32, 3.0, 4.0).unwrap().to_bits(),
        1.5_f32.to_bits()
    );
    assert_eq!(
        graetz(2.0_f64, 4.0, 8.0, 2.0).unwrap().to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        boiling(8.0_f32, 2.0, 4.0).unwrap().to_bits(),
        1.0_f32.to_bits()
    );
}

fn replay<T: Float>(text: &str) {
    let mut previous = std::collections::HashMap::new();
    let mut counts = [0; 3];
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
    );
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let a: Vec<T> = f[1]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let got = value(f[0], &a);
        counts[0] += 1;
        if f[2] == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
        } else if let Some(want) = f[2].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
        } else {
            let y = got.unwrap().to_f64();
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            let bound = n(5) * (T::EPSILON.to_f64() * n(4) + T::MIN_POSITIVE.to_f64());
            assert!((y - n(3)).abs() <= bound, "O: {line}: {y}");
            if f[6] != "-" {
                assert!((y - n(6)).abs() <= bound + (n(6) - n(3)).abs(), "X: {line}");
                counts[1] += 1;
            }
            if f[7] == "up" {
                if let Some(last) = previous.insert(f[8], y) {
                    assert!(y > last, "P: {line}");
                    counts[2] += 1;
                }
            }
        }
    }
    assert_eq!(counts[0], 37);
    assert!(counts[1] >= 16);
    assert_eq!(counts[2], 4);
}

#[test]
fn all_rows_replay() {
    // Exercise the shared replay contract alongside the additional data-file replay.
    assert!(
        common::replay::<f64, _>("stanton", |a, _| {
            ricemath_dimensional::heat::stanton(a[0], a[1], a[2], a[3]).map(common::Out::Value)
        })
        .counts()
        .0 > 0
    );
    replay::<f64>(include_str!("data/heat2.tsv"));
    replay::<f32>(include_str!("data/heat2_f32.tsv"));
}

macro_rules! properties {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            for dt in [-3.7, 0.0, 2.7] {
                let ja = jakob::<$t>(1.3, dt, 4.1).unwrap();
                assert_eq!(ja.to_bits(), stefan::<$t>(1.3, dt, 4.1).unwrap().to_bits());
                assert_eq!(ja.signum().to_bits(), dt.signum().to_bits());
            }
            assert_eq!(jakob::<$t>(1.3, 0.0, 4.1).unwrap().to_bits(), <$t>::ZERO.to_bits());
            assert_eq!(graetz::<$t>(0.0, 1.3, 2.7, 4.1).unwrap().to_bits(), <$t>::ZERO.to_bits());
            assert_eq!(boiling::<$t>(0.0, 1.3, 4.1).unwrap().to_bits(), <$t>::ZERO.to_bits());
            let gz = graetz::<$t>(1.3, 2.7, 3.1, 4.1).unwrap();
            assert_eq!((4.0 * gz).to_bits(), graetz::<$t>(1.3, 5.4, 3.1, 4.1).unwrap().to_bits());
            for name in ["jakob", "stefan", "graetz", "boiling"] {
                let len = if name == "graetz" { 4 } else { 3 };
                for i in 0..len {
                    for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY, -1.0, 0.0] {
                        if bad.is_finite() && ((i == 1 && matches!(name, "jakob" | "stefan"))
                            || (i == 0 && matches!(name, "graetz" | "boiling") && bad.to_bits() == <$t>::ZERO.to_bits())) { continue; }
                        let mut a = [<$t>::ONE; 4];
                        a[i] = bad;
                        let names = match name { "jakob" => ["cp", "dt", "h_fg", ""], "stefan" => ["cp", "dt", "l_f", ""], "graetz" => ["v", "d", "x", "alpha"], _ => ["q", "mass_flux", "h_fg", ""] };
                        assert!(matches!(value(name, &a), Err(Error::InvalidInput { name, .. }) if name == names[i]));
                        a[0] = <$t>::NAN;
                        assert!(matches!(value(name, &a), Err(Error::InvalidInput { name, .. }) if name == names[0]));
                    }
                }
            }
        }
    };
}
properties!(properties_f64, f64);
properties!(properties_f32, f32);
