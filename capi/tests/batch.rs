//! Given batch buffers, the C boundary preserves scalar bits and reports the first bad row.
use ricemath_dimensional_capi::*;

macro_rules! verify {
    ($test:ident, $batch:ident, $scalar:ident, ($($arg:ident),+)) => {
        #[test]
        fn $test() {
            for n in [0, 1, 64, 65] {
                $(let $arg: Vec<f64> = (0..n).map(|i| f64::from(u8::try_from(i).unwrap()) + 0.5).collect();)+
                let mut out = vec![7.0_f64; n];
                let mut index = 99;
                // SAFETY: every pointer addresses live disjoint storage of the stated length.
                let code = unsafe { $batch($($arg.as_ptr(), n,)+ out.as_mut_ptr(), n, &raw mut index, core::ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(index, usize::MAX);
                for i in 0..n {
                    let mut expected = 0.0_f64;
                    // SAFETY: expected is a live output and scalar arguments have no pointers.
                    assert_eq!(unsafe { $scalar($($arg[i],)+ &raw mut expected, core::ptr::null_mut()) }, 0);
                    assert_eq!(out[i].to_bits(), expected.to_bits());
                }
            }
        }
    };
}
verify!(
    reynolds_bits,
    rm_dimensional_reynolds_batch,
    rm_dimensional_reynolds,
    (rho, v, l, mu)
);
verify!(
    mach_bits,
    rm_dimensional_mach_batch,
    rm_dimensional_mach,
    (v, c)
);
verify!(
    prandtl_bits,
    rm_dimensional_prandtl_batch,
    rm_dimensional_prandtl,
    (cp, mu, k)
);
verify!(
    nusselt_bits,
    rm_dimensional_nusselt_batch,
    rm_dimensional_nusselt,
    (h, l, k)
);

#[test]
fn bad_rows_lengths_and_pointers() {
    let a = [1.0, -1.0, 3.0, -2.0];
    let b = [2.0; 4];
    let mut out = [7.0_f64; 4];
    let mut index = 99;
    let mut detail = core::mem::MaybeUninit::uninit();
    // SAFETY: all pointers address live storage of the stated length.
    let code = unsafe {
        rm_dimensional_mach_batch(
            a.as_ptr(),
            4,
            b.as_ptr(),
            4,
            out.as_mut_ptr(),
            4,
            &raw mut index,
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 257);
    assert_eq!(index, 1);
    assert_eq!(out[0], 0.5);
    assert_eq!(out[2], 1.5);
    assert!(out[1].is_nan() && out[3].is_nan());
    // SAFETY: the export initialized detail.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.code, code);
    out.fill(7.0);
    index = 99;
    // SAFETY: the short input remains valid for its stated length.
    assert_ne!(
        // SAFETY: pointers address live local buffers, or the null input being tested.
        unsafe {
            rm_dimensional_mach_batch(
                a.as_ptr(),
                4,
                b.as_ptr(),
                3,
                out.as_mut_ptr(),
                4,
                &raw mut index,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out, [7.0; 4]);
    assert_eq!(index, 99);
    // SAFETY: deliberately null input is rejected before any access.
    assert_eq!(
        // SAFETY: pointers address live local buffers, or the null input being tested.
        unsafe {
            rm_dimensional_mach_batch(
                core::ptr::null(),
                0,
                b.as_ptr(),
                0,
                out.as_mut_ptr(),
                0,
                &raw mut index,
                core::ptr::null_mut(),
            )
        },
        259
    );
}
