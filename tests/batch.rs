//! Batch calls give the bits of the plain function, row by row.

use ricemath_dimensional::batch::{mach_batch, nusselt_batch, prandtl_batch, reynolds_batch};
use ricemath_dimensional::{Error, mach, nusselt, prandtl, reynolds};

const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn column(n: usize, seed: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 + ((i * 7 + seed * 13) % 29) as f64 * 0.375)
        .collect()
}

fn same(out: &[f64], want: &[f64]) {
    assert_eq!(out.len(), want.len());
    for (a, b) in out.iter().zip(want) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn reynolds_matches_plain() {
    for n in LENGTHS {
        let (a, b, c, d) = (column(n, 1), column(n, 2), column(n, 3), column(n, 4));
        let mut out = vec![0.0; n];
        assert_eq!(reynolds_batch(&a, &b, &c, &d, &mut out), Ok(None));
        let want: Vec<f64> = (0..n)
            .map(|i| reynolds(a[i], b[i], c[i], d[i]).unwrap())
            .collect();
        same(&out, &want);
    }
}

#[test]
fn mach_matches_plain() {
    for n in LENGTHS {
        let (a, b) = (column(n, 1), column(n, 2));
        let mut out = vec![0.0; n];
        assert_eq!(mach_batch(&a, &b, &mut out), Ok(None));
        let want: Vec<f64> = (0..n).map(|i| mach(a[i], b[i]).unwrap()).collect();
        same(&out, &want);
    }
}

#[test]
fn prandtl_and_nusselt_match_plain() {
    for n in LENGTHS {
        let (a, b, c) = (column(n, 5), column(n, 6), column(n, 7));
        let mut out = vec![0.0; n];
        assert_eq!(prandtl_batch(&a, &b, &c, &mut out), Ok(None));
        let want: Vec<f64> = (0..n)
            .map(|i| prandtl(a[i], b[i], c[i]).unwrap())
            .collect();
        same(&out, &want);
        assert_eq!(nusselt_batch(&a, &b, &c, &mut out), Ok(None));
        let want: Vec<f64> = (0..n).map(|i| nusselt(a[i], b[i], c[i]).unwrap()).collect();
        same(&out, &want);
    }
}

#[test]
fn bad_element_gives_nan_and_first_index() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let n = 65;
        let mut a = column(n, 1);
        let b = column(n, 2);
        a[40] = bad;
        a[50] = bad;
        let mut out = vec![0.0; n];
        let got = mach_batch(&a, &b, &mut out).unwrap();
        let plain = mach(a[40], b[40]).unwrap_err();
        assert_eq!(got, Some((40, plain)));
        for i in 0..n {
            if i == 40 || i == 50 {
                assert_eq!(out[i].to_bits(), f64::NAN.to_bits());
            } else {
                assert_eq!(out[i].to_bits(), mach(a[i], b[i]).unwrap().to_bits());
            }
        }
    }
}

#[test]
fn length_errors() {
    let a = [1.0; 3];
    let mut out = [7.0; 3];
    let mut short = [7.0; 2];
    assert!(matches!(
        mach_batch(&a, &a[..2], &mut out),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        mach_batch(&a[..2], &a, &mut out),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(
        reynolds_batch(&a, &a, &a, &a, &mut short),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        prandtl_batch(&a, &a, &a[..1], &mut out),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        nusselt_batch(&a, &a[..1], &a, &mut out),
        Err(Error::InvalidInput { name: "l", .. })
    ));
    assert_eq!(out, [7.0; 3]);
}
