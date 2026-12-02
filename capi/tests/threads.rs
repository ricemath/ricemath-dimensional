//! Independent outputs stay identical across scoped concurrent calls.
#![cfg(test)]
use ricemath_dimensional::{Dimension, catalog};
use ricemath_dimensional_capi::*;
type Result = (i32, String, RmDimensionalErrorDetail);
type Call = (i32, fn() -> Result);
macro_rules! c {
    ($f:ident($($a:expr),* $(,)?)) => {{
        let mut detail = RmDimensionalErrorDetail {
            code: -1, set: u32::MAX, expected: 77, found: 77, index: 77,
            expected_value: 77., found_value: 77., field: [120;32], reason: [120;128],
        };
        // SAFETY: all non-null pointers refer to live locals with the specified lengths.
        let code = unsafe { $f($($a,)* &raw mut detail) };
        (code, detail)
    }};
}
macro_rules! scalar {
    ($f:ident($($a:expr),*), $marker:expr) => { || {
        let mut out = $marker;
        let code = c!($f($($a,)* &raw mut out));
        (code.0,format!("{:?}",out.to_bits()),code.1)
    }};
}
#[rustfmt::skip]
fn calls() -> [Call;13] {
    [
        (0,scalar!(rm_dimensional_reynolds(998.2,1.5,0.05,0.001_002),-777_f64)),
        (0,scalar!(rm_dimensional_reynolds_f32(998.2,1.5,0.05,0.001_002),-777_f32)),
        (0,scalar!(rm_dimensional_rayleigh(8.,2.,4.,2.,4.,8.),-777_f64)),
        (0,|| {
            let vars = [Dimension::TIME,Dimension::LENGTH,Dimension::MASS,Dimension::ACCELERATION].map(|d| dimension_of(&d));
            let (mut out,mut n) = ([[777;16];5],777);
            let code = c!(rm_dimensional_nullspace_basis(vars.as_ptr(),vars.len(),out.as_mut_ptr(),out.len(),&raw mut n));
            (code.0,format!("{n} {out:?}"),code.1)
        }),
        (0,|| {
            let vars = [Dimension::AREA,Dimension::LENGTH,Dimension::TIME].map(|d| dimension_of(&d));
            let (rep,mut out,mut n) = ([0,2],[[RmDimensionalRational { num:777,den:1 };16];4],777);
            let code = c!(rm_dimensional_pi_groups(vars.as_ptr(),vars.len(),rep.as_ptr(),rep.len(),out.as_mut_ptr(),out.len(),&raw mut n));
            (code.0,format!("{n} {out:?}"),code.1)
        }),
        (0,|| {
            let d = dimension_of(&Dimension::PRESSURE);
            let (mut out,mut n) = ([77;99],777);
            let code = c!(rm_dimensional_format_dimension(&raw const d,out.as_mut_ptr(),out.len(),&raw mut n));
            (code.0,format!("{n} {out:?}"),code.1)
        }),
        (0,|| find("Re")),
        (1025,scalar!(rm_dimensional_reynolds(998.2,1.5,0.05,0.),-777_f64)),
        (2,scalar!(rm_dimensional_reynolds(f64::MAX,f64::MAX,1.,1.),-777_f64)),
        (1283,|| { let (code,detail) = c!(rm_dimensional_reynolds(1.,1.,1.,1.,core::ptr::null_mut())); (code,String::new(),detail) }),
        (769,scalar!(rm_dimensional_eckert(1.,1.,0.),-777_f64)),
        (513,|| {
            let mut out = RmDimensionalRational { num:777,den:1 };
            let code = c!(rm_dimensional_rational_new(1,0,&raw mut out));
            (code.0,format!("{out:?}"),code.1)
        }),
        (257,|| find("Xx")),
    ]
}
fn find(s: &str) -> Result {
    let mut out = number_of(&catalog()[1]).unwrap();
    let code = c!(rm_dimensional_find(
        s.as_ptr().cast(),
        s.len(),
        &raw mut out
    ));
    (code.0, format!("{out:?}"), code.1)
}
#[test]
#[rustfmt::skip]
fn threads() {
    let calls = calls();
    let baseline = std::thread::scope(|s| s.spawn(|| calls.iter().map(|(_, f)| f()).collect::<Vec<_>>()).join().unwrap());
    for ((code, _), got) in calls.iter().zip(&baseline) {
        assert_eq!(*code, got.0);
        assert_eq!(got.2.code, *code);
        let text = |v: &[core::ffi::c_char]| v.iter().map(|b| char::from(b.to_ne_bytes()[0])).take_while(|b| *b != '\0').collect::<String>();
        let field = match code { 1025 => "mu", 2 => "", 1283 => "out", 769 => "dt", 513 => "divisor", 257 => "symbol", _ => "" };
        assert_eq!(text(&got.2.field), field);
        if *code == 257 { assert_eq!(text(&got.2.reason), "must be a known catalog symbol"); }
        if *code == 0 {
            assert_eq!(got.2, RmDimensionalErrorDetail {
                code: 0, set: 0, expected: 0, found: 0, index: 0,
                expected_value: 0., found_value: 0., field: [0;32], reason: [0;128],
            });
        }
    }
    std::thread::scope(|s| {
        for start in 0..4 {
            let (calls, baseline) = (&calls, &baseline);
            s.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..calls.len() {
                        let i = (start + offset) % calls.len();
                        assert_eq!((calls[i].1)(), baseline[i], "call {i}, start {start}");
                    }
                }
            });
        }
    });
}
