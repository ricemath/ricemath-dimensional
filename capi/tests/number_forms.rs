//! Generated C number forms must cover every indexed scalar function.
use ricemath_dimensional_capi::*;

#[test]
fn indexed_forms_have_c_declarations() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_dimensional.h")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split("\t").collect();
        if cells[2] != "yes" {
            continue;
        }
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] != "-" {
                assert!(
                    header.contains(&format!("rm_dimensional_{}_{}(", cells[1], suffix)),
                    "missing {} {suffix}",
                    cells[1]
                );
            }
        }
    }
}

#[test]
fn rounded_forms_refuse_inexact_integers_and_keep_outputs() {
    // Given 2^53 + 1, when a rounded form is called, then it fails without writing output.
    let big = 9_007_199_254_740_993_i64;
    let mut out = 17.0;
    let mut detail = core::mem::MaybeUninit::uninit();
    // SAFETY: all output pointers refer to live aligned local storage without overlap.
    unsafe {
        let code = rm_dimensional_froude_i64(big, 2, 4, &raw mut out, detail.as_mut_ptr());
        assert_eq!(code, 257);
        assert_eq!(detail.assume_init().code, code);
        assert_eq!(out, 17.0);
        let code = rm_dimensional_froude_ratio(
            RmRatio { num: big, den: 1 },
            RmRatio { num: 2, den: 1 },
            RmRatio { num: 4, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        );
        assert_eq!(code, 257);
        assert_eq!(out, 17.0);
    }
}

#[test]
fn exact_forms_keep_wide_values_and_report_narrowing() {
    // Given exact values, when a C ratio cannot hold the result, then no output is written.
    let big = 9_007_199_254_740_993_i64;
    let mut out = RmRatio { num: 17, den: 1 };
    // SAFETY: the local output is aligned and valid, and detail is null.
    unsafe {
        assert_eq!(
            rm_dimensional_mach_i64(big, 1, &raw mut out, core::ptr::null_mut()),
            0
        );
        assert_eq!(out, RmRatio { num: big, den: 1 });
        assert_eq!(
            rm_dimensional_mach_i64(big, big, &raw mut out, core::ptr::null_mut()),
            0
        );
        assert_eq!(out, RmRatio { num: 1, den: 1 });
        assert_eq!(
            rm_dimensional_reynolds_i64(i64::MAX, 2, 1, 1, &raw mut out, core::ptr::null_mut()),
            2
        );
        assert_eq!(out, RmRatio { num: 1, den: 1 });
        assert_eq!(
            rm_dimensional_mach_ratio(
                RmRatio {
                    num: 1,
                    den: i64::MAX
                },
                RmRatio { num: 2, den: 1 },
                &raw mut out,
                core::ptr::null_mut()
            ),
            2
        );
        assert_eq!(out, RmRatio { num: 1, den: 1 });
    }
}

#[test]
fn ratio_errors_are_stateless_and_null_output_wins() {
    // Given invalid ratios, when called, then argument details identify the fault and success clears them.
    let mut out = RmRatio { num: 17, den: 1 };
    let mut detail = core::mem::MaybeUninit::uninit();
    let good = RmRatio { num: 1, den: 1 };
    let bad = RmRatio { num: 1, den: 0 };
    // SAFETY: outputs are distinct, aligned local storage, or null as tested.
    unsafe {
        assert_eq!(
            rm_dimensional_mach_ratio(good, bad, &raw mut out, detail.as_mut_ptr()),
            513
        );
        let fault = detail.assume_init();
        assert_eq!(fault.code, 513);
        assert_eq!(fault.field[0], core::ffi::c_char::from_ne_bytes([b'c']));
        assert_eq!(out.num, 17);
        assert_eq!(
            rm_dimensional_mach_ratio(bad, bad, core::ptr::null_mut(), detail.as_mut_ptr()),
            771
        );
        assert_eq!(
            rm_dimensional_mach_ratio(good, good, &raw mut out, detail.as_mut_ptr()),
            0
        );
        let success = detail.assume_init();
        assert_eq!(success.code, 0);
        assert!(success.field.iter().all(|c| *c == 0));
        assert!(success.reason.iter().all(|c| *c == 0));
        assert_eq!(
            rm_dimensional_euler_ratio(
                RmRatio { num: 8, den: -2 },
                good,
                good,
                &raw mut out,
                core::ptr::null_mut()
            ),
            0
        );
        assert_eq!(out, RmRatio { num: -4, den: 1 });
    }
}

#[test]
fn single_precision_range_errors_preserve_outputs() {
    // Given values above f32 range, when evaluated in f32, then input and result errors stay explicit.
    let mut out = 17.0;
    // SAFETY: the local output is aligned and valid, and detail is null.
    unsafe {
        assert_eq!(
            rm_dimensional_mach_f32(f32::INFINITY, 1.0, &raw mut out, core::ptr::null_mut()),
            257
        );
        assert_eq!(
            rm_dimensional_mach_f32(f32::MAX, 0.5, &raw mut out, core::ptr::null_mut()),
            2
        );
        assert_eq!(out, 17.0);
    }
}
