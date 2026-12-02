//! The C interface of `ricemath-dimensional`: stateless and without allocation.
//!
//! Each function that computes returns an `i32` code and writes its result through a caller
//! pointer. The code is 0 on success. Else it is `kind + 256 * (position + 1)`, where `position`
//! is the 0-based place of the argument in the C parameter list, or the kind alone when no
//! argument applies. The library keeps no state, so a caller may change the OS thread between two
//! calls. An output changes only on success.
//!
//! Each named number has a `double` function and a `float` function (suffix `_f32`).
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_dimensional::{Error, Float, convection, flow, forces, heat, mass};

// The core functions return errors and do not panic. A static library is the last Rust artifact of
// a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_DIMENSIONAL_OK: i32 = 0;
/// An argument is not valid (`Error::InvalidInput`).
pub const RM_DIMENSIONAL_INVALID_INPUT: i32 = 1;
/// The arguments are valid, but there is no value (`Error::NoValue`).
pub const RM_DIMENSIONAL_NO_VALUE: i32 = 2;
/// A pointer argument is null.
pub const RM_DIMENSIONAL_NULL_POINTER: i32 = 3;
/// The call panicked (only with the feature `std`).
pub const RM_DIMENSIONAL_PANIC: i32 = 4;
/// An error of the core that this version does not know.
pub const RM_DIMENSIONAL_UNKNOWN_ERROR: i32 = 5;

/// `kind` at the 0-based parameter `position`, or `kind` alone without a position.
fn at(kind: i32, position: Option<usize>) -> i32 {
    match position.and_then(|p| i32::try_from(p).ok()) {
        Some(p) => kind + 256 * (p + 1),
        None => kind,
    }
}

/// The code of the core error `e`; `inputs` are the C parameter names in order.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_DIMENSIONAL_INVALID_INPUT, Some(*name)),
        Error::NoValue { .. } => (RM_DIMENSIONAL_NO_VALUE, None),
        _ => (RM_DIMENSIONAL_UNKNOWN_ERROR, None),
    };
    let find = |wanted: &str| inputs.iter().position(|input| *input == wanted);
    let position = match name {
        // The core name of a zero divisor is not a C parameter name.
        Some("divisor") => find("den").or_else(|| find("b")),
        Some(name) => find(name),
        None => None,
    };
    at(kind, position)
}

/// Why an adapter failed.
enum Fail {
    /// An error of the core.
    Core(Error),
    /// A kind at the C parameter with this name, and the reason.
    At(i32, &'static str, &'static str),
}

/// The reason of a panic.
const PANIC_REASON: &str = "the library had an internal error";

/// A flag of `set`: `expected` holds a number.
pub const RM_DIMENSIONAL_DETAIL_EXPECTED: u32 = 1;
/// A flag of `set`: `found` holds a number.
pub const RM_DIMENSIONAL_DETAIL_FOUND: u32 = 2;
/// A flag of `set`: `index` holds a number.
pub const RM_DIMENSIONAL_DETAIL_INDEX: u32 = 4;
/// A flag of `set`: `expected_value` holds a number.
pub const RM_DIMENSIONAL_DETAIL_EXPECTED_VALUE: u32 = 8;
/// A flag of `set`: `found_value` holds a number.
pub const RM_DIMENSIONAL_DETAIL_FOUND_VALUE: u32 = 16;

/// The error details that the caller owns. The library writes it once per call and keeps no copy.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDimensionalErrorDetail {
    /// The code that the function returns.
    pub code: i32,
    /// The flags of the numbers that hold a value; a number without its flag is 0.
    pub set: u32,
    /// An expected count or size (flag `RM_DIMENSIONAL_DETAIL_EXPECTED`).
    pub expected: u64,
    /// A found count or size (flag `RM_DIMENSIONAL_DETAIL_FOUND`).
    pub found: u64,
    /// An index (flag `RM_DIMENSIONAL_DETAIL_INDEX`).
    pub index: u64,
    /// An expected value (flag `RM_DIMENSIONAL_DETAIL_EXPECTED_VALUE`).
    pub expected_value: f64,
    /// A found value (flag `RM_DIMENSIONAL_DETAIL_FOUND_VALUE`).
    pub found_value: f64,
    /// The core name of the argument, UTF-8, 0 at the end; empty if none.
    pub field: [c_char; 32],
    /// The reason, UTF-8, 0 at the end.
    pub reason: [c_char; 128],
}

impl RmDimensionalErrorDetail {
    /// All bytes 0: the detail of a success.
    const ZERO: Self = Self {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
}

/// A small error record; the 208-byte detail is too large for a `Result` error.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Copies `text` to `dst`, cut at a character boundary to leave one 0 byte at the end.
fn copy_text(dst: &mut [c_char], text: &str) {
    let mut n = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(n) {
        n = n.saturating_sub(1);
    }
    let bytes = text.as_bytes().get(..n).unwrap_or_default();
    for (d, b) in dst.iter_mut().zip(bytes) {
        *d = c_char::from_ne_bytes([*b]);
    }
}

impl Fault {
    /// The detail struct of this fault: all zero, then the two texts.
    #[must_use]
    pub fn detail(&self) -> RmDimensionalErrorDetail {
        let mut d = RmDimensionalErrorDetail::ZERO;
        d.code = self.code;
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}

/// The fault of the core error `e`; `inputs` are the C parameter names in order.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

/// The fault of `fail`; `names` are the C parameter names in order.
fn fail_fault(fail: &Fail, names: &[&str]) -> Fault {
    match fail {
        Fail::Core(e) => fault_of(e, names),
        Fail::At(kind, name, reason) => Fault {
            code: at(*kind, names.iter().position(|n| n == name)),
            field: name,
            reason,
        },
    }
}

/// Runs the body of a C function and gives its result. With `std`, a panic does not leave it.
fn run(names: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(body));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(body());
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(fail)) => Err(fail_fault(&fail, names)),
        Err(_) => Err(Fault {
            code: RM_DIMENSIONAL_PANIC,
            field: "",
            reason: PANIC_REASON,
        }),
    }
}

/// Writes the detail (if `detail` is not null) once and gives the code. Never reads `detail`.
fn finish(result: Result<(), Fault>, detail: *mut RmDimensionalErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_DIMENSIONAL_OK, RmDimensionalErrorDetail::ZERO),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the caller of the export gives a null or an aligned pointer valid for a write.
        unsafe { detail.write(value) };
    }
    code
}

/// Writes `value` to `out`.
///
/// # Safety
///
/// `out` is not null, is aligned and is valid for one write of `T`.
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the caller gives a pointer that is valid for one write.
    unsafe { out.write(value) }
}

/// The Rust type of an argument kind for the float type `$t`.
macro_rules! ty {
    (value, $t:ty) => {
        $t
    };
    (out, $t:ty) => {
        *mut $t
    };
}

/// Whether an argument is a null pointer; a value is never one.
macro_rules! is_null {
    (value, $arg:ident) => {
        false
    };
    (out, $arg:ident) => {
        $arg.is_null()
    };
}

/// One exported C function of the float type `$t`.
macro_rules! export_one {
    ($doc:literal, $name:ident, $t:ty, $adapter:ident, ($($arg:ident: $kind:tt),+)) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// Each pointer argument is null, or is aligned and valid for the access that the
        /// function makes. `detail` is null, or is aligned and valid for a write of one struct,
        /// and overlaps no other argument (not checked). Use one struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: ty!($kind, $t),)+ detail: *mut RmDimensionalErrorDetail) -> i32 {
            let names: &[&str] = &[$(stringify!($arg)),+];
            $(
                if is_null!($kind, $arg) {
                    let fail = Fail::At(RM_DIMENSIONAL_NULL_POINTER, stringify!($arg), "the pointer is null");
                    return finish(Err(fail_fault(&fail, names)), detail);
                }
            )+
            // SAFETY: no pointer is null, and the caller keeps the rules of `# Safety`.
            finish(run(names, || unsafe { $adapter($($arg),+) }), detail)
        }
    };
}

/// The `f64` and the `f32` C function of one generic adapter.
macro_rules! export {
    ($doc:literal, $name:ident, $name_f32:ident, $adapter:ident, $args:tt) => {
        export_one!($doc, $name, f64, $adapter, $args);
        export_one!($doc, $name_f32, f32, $adapter, $args);
    };
}

/// The adapter of a core function that takes float values and returns one float.
macro_rules! float_adapter {
    ($name:ident, $core:path, ($($arg:ident),+)) => {
        unsafe fn $name<T: Float>($($arg: T,)+ out: *mut T) -> Result<(), Fail> {
            let value = $core($($arg),+).map_err(Fail::Core)?;
            // SAFETY: the exported function checked that `out` is not null.
            unsafe { put(out, value) };
            Ok(())
        }
    };
}

float_adapter!(reynolds, flow::reynolds, (rho, v, l, mu));
float_adapter!(reynolds_kinematic, flow::reynolds_kinematic, (v, l, nu));
float_adapter!(mach, flow::mach, (v, c));
float_adapter!(froude, flow::froude, (v, g, l));
float_adapter!(euler, flow::euler, (dp, rho, v));
float_adapter!(strouhal, forces::strouhal, (f, l, v));
float_adapter!(knudsen, forces::knudsen, (lambda, l));
float_adapter!(weber, forces::weber, (rho, v, l, sigma));
float_adapter!(capillary, forces::capillary, (mu, v, sigma));
float_adapter!(bond, forces::bond, (drho, g, l, sigma));
float_adapter!(prandtl, heat::prandtl, (cp, mu, k));
float_adapter!(nusselt, heat::nusselt, (h, l, k));
float_adapter!(biot, heat::biot, (h, l, k));
float_adapter!(peclet, heat::peclet, (v, l, alpha));
float_adapter!(stanton, heat::stanton, (h, rho, v, cp));
float_adapter!(fourier, heat::fourier, (alpha, t, l));
float_adapter!(schmidt, mass::schmidt, (nu, d));
float_adapter!(sherwood, mass::sherwood, (hm, l, d));
float_adapter!(lewis, mass::lewis, (alpha, d));
float_adapter!(mass_peclet, mass::mass_peclet, (v, l, d));
float_adapter!(grashof, convection::grashof, (g, beta, dt, l, nu));
float_adapter!(rayleigh, convection::rayleigh, (g, beta, dt, l, nu, alpha));
float_adapter!(richardson, convection::richardson, (g, beta, dt, l, v));
float_adapter!(eckert, convection::eckert, (v, cp, dt));

export!("The Reynolds number `rho v l / mu`.", rm_dimensional_reynolds, rm_dimensional_reynolds_f32, reynolds, (rho: value, v: value, l: value, mu: value, out: out));
export!("The Reynolds number `v l / nu`.", rm_dimensional_reynolds_kinematic, rm_dimensional_reynolds_kinematic_f32, reynolds_kinematic, (v: value, l: value, nu: value, out: out));
export!("The Mach number `v / c`.", rm_dimensional_mach, rm_dimensional_mach_f32, mach, (v: value, c: value, out: out));
export!("The Froude number `v / sqrt(g l)`.", rm_dimensional_froude, rm_dimensional_froude_f32, froude, (v: value, g: value, l: value, out: out));
export!("The Euler number `dp / (rho v^2)`.", rm_dimensional_euler, rm_dimensional_euler_f32, euler, (dp: value, rho: value, v: value, out: out));
export!("The Strouhal number `f l / v`.", rm_dimensional_strouhal, rm_dimensional_strouhal_f32, strouhal, (f: value, l: value, v: value, out: out));
export!("The Knudsen number `lambda / l`.", rm_dimensional_knudsen, rm_dimensional_knudsen_f32, knudsen, (lambda: value, l: value, out: out));
export!("The Weber number `rho v^2 l / sigma`.", rm_dimensional_weber, rm_dimensional_weber_f32, weber, (rho: value, v: value, l: value, sigma: value, out: out));
export!("The capillary number `mu v / sigma`.", rm_dimensional_capillary, rm_dimensional_capillary_f32, capillary, (mu: value, v: value, sigma: value, out: out));
export!("The Bond number `drho g l^2 / sigma`.", rm_dimensional_bond, rm_dimensional_bond_f32, bond, (drho: value, g: value, l: value, sigma: value, out: out));
export!("The Prandtl number `cp mu / k`.", rm_dimensional_prandtl, rm_dimensional_prandtl_f32, prandtl, (cp: value, mu: value, k: value, out: out));
export!("The Nusselt number `h l / k`.", rm_dimensional_nusselt, rm_dimensional_nusselt_f32, nusselt, (h: value, l: value, k: value, out: out));
export!("The Biot number `h l / k`.", rm_dimensional_biot, rm_dimensional_biot_f32, biot, (h: value, l: value, k: value, out: out));
export!("The heat transfer Peclet number `v l / alpha`.", rm_dimensional_peclet, rm_dimensional_peclet_f32, peclet, (v: value, l: value, alpha: value, out: out));
export!("The Stanton number `h / (rho v cp)`.", rm_dimensional_stanton, rm_dimensional_stanton_f32, stanton, (h: value, rho: value, v: value, cp: value, out: out));
export!("The Fourier number `alpha t / l^2`.", rm_dimensional_fourier, rm_dimensional_fourier_f32, fourier, (alpha: value, t: value, l: value, out: out));
export!("The Schmidt number `nu / d`.", rm_dimensional_schmidt, rm_dimensional_schmidt_f32, schmidt, (nu: value, d: value, out: out));
export!("The Sherwood number `hm l / d`.", rm_dimensional_sherwood, rm_dimensional_sherwood_f32, sherwood, (hm: value, l: value, d: value, out: out));
export!("The Lewis number `alpha / d`.", rm_dimensional_lewis, rm_dimensional_lewis_f32, lewis, (alpha: value, d: value, out: out));
export!("The mass transfer Peclet number `v l / d`.", rm_dimensional_mass_peclet, rm_dimensional_mass_peclet_f32, mass_peclet, (v: value, l: value, d: value, out: out));
export!("The Grashof number `g beta dt l^3 / nu^2`.", rm_dimensional_grashof, rm_dimensional_grashof_f32, grashof, (g: value, beta: value, dt: value, l: value, nu: value, out: out));
export!("The Rayleigh number `g beta dt l^3 / (nu alpha)`.", rm_dimensional_rayleigh, rm_dimensional_rayleigh_f32, rayleigh, (g: value, beta: value, dt: value, l: value, nu: value, alpha: value, out: out));
export!("The Richardson number `g beta dt l / v^2`.", rm_dimensional_richardson, rm_dimensional_richardson_f32, richardson, (g: value, beta: value, dt: value, l: value, v: value, out: out));
export!("The Eckert number `v^2 / (cp dt)`.", rm_dimensional_eckert, rm_dimensional_eckert_f32, eckert, (v: value, cp: value, dt: value, out: out));

/// The kind of a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_error_kind(code: i32) -> i32 {
    code & 255
}
/// The name of the kind of a code, as a C text that lives for the whole program.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_dimensional_error_kind_name(code: i32) -> *const c_char { match code & 255 { 0 => c"ok", 1 => c"invalid_input", 2 => c"no_value", 3 => c"null_pointer", 4 => c"panic", 5 => c"unknown_error", _ => c"unknown" }.as_ptr() }
/// The version of the library, as a C text that lives for the whole program.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

/// `VERSION` with a 0 byte.
static VERSION_C: [u8; ricemath_dimensional::VERSION.len() + 1] = const {
    let text = ricemath_dimensional::VERSION.as_bytes();
    let mut out = [0u8; ricemath_dimensional::VERSION.len() + 1];
    let mut i = 0;
    while i < text.len() {
        out[i] = text[i];
        i += 1;
    }
    out
};

#[cfg(test)]
mod tests {
    use super::*;

    /// A value that no test call gives, to see that an output did not change.
    const UNSET: f32 = -77.25;

    /// One named number: its C and core functions in both types and two argument sets.
    struct Row {
        c64: fn(&[f64], *mut f64) -> i32,
        c32: fn(&[f32], *mut f32) -> i32,
        core64: fn(&[f64]) -> Result<f64, Error>,
        core32: fn(&[f32]) -> Result<f32, Error>,
        /// Group (a): general test numbers.
        general: &'static [f32],
        /// Group (b): test numbers with an exact value, and that value.
        exact: &'static [f32],
        value: f32,
    }

    macro_rules! row {
        ($c64:ident, $c32:ident, $core:path, ($($i:literal),+), $general:expr, $exact:expr, $value:expr) => {
            Row {
                // SAFETY: the tests give a null pointer or a pointer to a live local.
                c64: |a, out| unsafe { $c64($(a[$i],)+ out, core::ptr::null_mut()) },
                // SAFETY: as above.
                c32: |a, out| unsafe { $c32($(a[$i],)+ out, core::ptr::null_mut()) },
                core64: |a| $core($(a[$i]),+),
                core32: |a| $core($(a[$i]),+),
                general: &$general,
                exact: &$exact,
                value: $value,
            }
        };
    }

    #[rustfmt::skip]
    fn rows() -> [Row; 24] {
        [
            row!(rm_dimensional_reynolds, rm_dimensional_reynolds_f32, flow::reynolds, (0, 1, 2, 3), [998.2, 1.5, 0.05, 0.001], [2.0, 3.0, 4.0, 8.0], 3.0),
            row!(rm_dimensional_reynolds_kinematic, rm_dimensional_reynolds_kinematic_f32, flow::reynolds_kinematic, (0, 1, 2), [1.5, 0.05, 1.1e-6], [3.0, 4.0, 8.0], 1.5),
            row!(rm_dimensional_mach, rm_dimensional_mach_f32, flow::mach, (0, 1), [100.1, 340.3], [1.0, 4.0], 0.25),
            row!(rm_dimensional_froude, rm_dimensional_froude_f32, flow::froude, (0, 1, 2), [3.1, 9.7, 1.3], [6.0, 2.0, 8.0], 1.5),
            row!(rm_dimensional_euler, rm_dimensional_euler_f32, flow::euler, (0, 1, 2), [-5.3, 1.2, 3.7], [-8.0, 2.0, 2.0], -1.0),
            row!(rm_dimensional_strouhal, rm_dimensional_strouhal_f32, forces::strouhal, (0, 1, 2), [3.3, 0.7, 1.9], [3.0, 2.0, 4.0], 1.5),
            row!(rm_dimensional_knudsen, rm_dimensional_knudsen_f32, forces::knudsen, (0, 1), [6.8e-8, 0.3], [1.0, 8.0], 0.125),
            row!(rm_dimensional_weber, rm_dimensional_weber_f32, forces::weber, (0, 1, 2, 3), [998.2, 1.3, 0.01, 0.07], [2.0, 3.0, 4.0, 8.0], 9.0),
            row!(rm_dimensional_capillary, rm_dimensional_capillary_f32, forces::capillary, (0, 1, 2), [0.001, 1.7, 0.07], [3.0, 2.0, 4.0], 1.5),
            row!(rm_dimensional_bond, rm_dimensional_bond_f32, forces::bond, (0, 1, 2, 3), [997.1, 9.7, 0.003, 0.07], [-2.0, 3.0, 4.0, 8.0], -12.0),
            row!(rm_dimensional_prandtl, rm_dimensional_prandtl_f32, heat::prandtl, (0, 1, 2), [4181.3, 0.001, 0.6], [2.0, 3.0, 4.0], 1.5),
            row!(rm_dimensional_nusselt, rm_dimensional_nusselt_f32, heat::nusselt, (0, 1, 2), [55.3, 0.7, 0.6], [3.0, 2.0, 4.0], 1.5),
            row!(rm_dimensional_biot, rm_dimensional_biot_f32, heat::biot, (0, 1, 2), [25.7, 0.03, 15.1], [5.0, 2.0, 4.0], 2.5),
            row!(rm_dimensional_peclet, rm_dimensional_peclet_f32, heat::peclet, (0, 1, 2), [1.3, 0.7, 1.4e-7], [3.0, 4.0, 8.0], 1.5),
            row!(rm_dimensional_stanton, rm_dimensional_stanton_f32, heat::stanton, (0, 1, 2, 3), [55.3, 1.2, 3.7, 1005.3], [8.0, 2.0, 4.0, 2.0], 0.5),
            row!(rm_dimensional_fourier, rm_dimensional_fourier_f32, heat::fourier, (0, 1, 2), [1.4e-7, 60.3, 0.03], [3.0, 8.0, 4.0], 1.5),
            row!(rm_dimensional_schmidt, rm_dimensional_schmidt_f32, mass::schmidt, (0, 1), [1.1e-6, 2.1e-9], [3.0, 2.0], 1.5),
            row!(rm_dimensional_sherwood, rm_dimensional_sherwood_f32, mass::sherwood, (0, 1, 2), [0.013, 0.7, 2.1e-5], [3.0, 4.0, 8.0], 1.5),
            row!(rm_dimensional_lewis, rm_dimensional_lewis_f32, mass::lewis, (0, 1), [2.2e-5, 2.6e-5], [5.0, 2.0], 2.5),
            row!(rm_dimensional_mass_peclet, rm_dimensional_mass_peclet_f32, mass::mass_peclet, (0, 1, 2), [1.3, 0.7, 2.1e-9], [5.0, 4.0, 8.0], 2.5),
            row!(rm_dimensional_grashof, rm_dimensional_grashof_f32, convection::grashof, (0, 1, 2, 3, 4), [9.7, 0.0034, -12.3, 0.7, 1.5e-5], [2.0, 0.5, 4.0, 2.0, 2.0], 8.0),
            row!(rm_dimensional_rayleigh, rm_dimensional_rayleigh_f32, convection::rayleigh, (0, 1, 2, 3, 4, 5), [9.7, 0.0034, 12.3, 0.7, 1.5e-5, 2.2e-5], [2.0, 0.5, 4.0, 2.0, 2.0, 4.0], 4.0),
            row!(rm_dimensional_richardson, rm_dimensional_richardson_f32, convection::richardson, (0, 1, 2, 3, 4), [9.7, 0.0034, 12.3, 0.7, 1.3], [2.0, 0.5, 4.0, 8.0, 4.0], 2.0),
            row!(rm_dimensional_eckert, rm_dimensional_eckert_f32, convection::eckert, (0, 1, 2), [30.3, 1005.3, -12.3], [4.0, 2.0, 4.0], 2.0),
        ]
    }

    fn wide(a: &[f32]) -> Vec<f64> {
        a.iter().copied().map(f64::from).collect()
    }

    #[test]
    fn outputs_have_the_bits_of_the_core_and_the_exact_values() {
        for row in rows() {
            for (args, value) in [(row.general, None), (row.exact, Some(row.value))] {
                let (mut y64, mut y32) = (f64::from(UNSET), UNSET);
                assert_eq!((row.c64)(&wide(args), &raw mut y64), RM_DIMENSIONAL_OK);
                assert_eq!((row.c32)(args, &raw mut y32), RM_DIMENSIONAL_OK);
                let (bits64, bits32) = (y64.to_bits(), y32.to_bits());
                assert_eq!(Ok(bits64), (row.core64)(&wide(args)).map(f64::to_bits));
                assert_eq!(Ok(bits32), (row.core32)(args).map(f32::to_bits));
                if let Some(value) = value {
                    assert_eq!(bits64, f64::from(value).to_bits());
                    assert_eq!(bits32, value.to_bits());
                }
            }
        }
    }

    #[test]
    fn nan_gives_the_position_and_no_output() {
        for row in rows() {
            for (k, code) in (0..row.exact.len()).zip((1..).map(|p| 1 + 256 * p)) {
                let mut args = row.exact.to_vec();
                args[k] = f32::NAN;
                let (mut y64, mut y32) = (f64::from(UNSET), UNSET);
                assert_eq!((row.c64)(&wide(&args), &raw mut y64), code);
                assert_eq!((row.c32)(&args, &raw mut y32), code);
                assert_eq!(y64.to_bits(), f64::from(UNSET).to_bits());
                assert_eq!(y32.to_bits(), UNSET.to_bits());
            }
        }
    }

    #[test]
    fn null_output_gives_its_position() {
        for row in rows() {
            let position = i32::try_from(row.exact.len()).unwrap();
            let code = 3 + 256 * (position + 1);
            assert_eq!((row.c64)(&wide(row.exact), core::ptr::null_mut()), code);
            assert_eq!((row.c32)(row.exact, core::ptr::null_mut()), code);
        }
    }

    #[test]
    fn zero_difference_overflow_and_null() {
        let mut y = f64::from(UNSET);
        let mut z = UNSET;
        let null = core::ptr::null_mut();
        let rows = rows();
        let (reynolds, eckert) = (&rows[0], &rows[23]);
        let codes = [
            (eckert.c64)(&[1.0, 1.0, 0.0], &raw mut y),
            (eckert.c32)(&[1.0, 1.0, 0.0], &raw mut z),
            (reynolds.c64)(&[1e300, 1e300, 1.0, 1e-300], &raw mut y),
            (reynolds.c32)(&[1e30, 1e30, 1.0, 1e-30], &raw mut z),
            (reynolds.c64)(&[1.0; 4], null),
            // The null check comes before the checks of the core.
            (reynolds.c64)(&[f64::NAN, 1.0, 1.0, 1.0], null),
        ];
        assert_eq!(codes, [769, 769, 2, 2, 1283, 1283]);
        assert_eq!(y.to_bits(), f64::from(UNSET).to_bits());
        assert_eq!(z.to_bits(), UNSET.to_bits());
    }

    #[test]
    fn codes_of_errors() {
        let invalid = |name| Error::InvalidInput { name, reason: "r" };
        assert_eq!(error_code(&invalid("b"), &["a", "b"]), 513);
        assert_eq!(error_code(&invalid("divisor"), &["num", "den", "out"]), 513);
        assert_eq!(error_code(&invalid("divisor"), &["a", "b", "out"]), 513);
        assert_eq!(error_code(&invalid("divisor"), &["a"]), 1);
        assert_eq!(error_code(&invalid("other"), &["a"]), 1);
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["a"]), 2);
        assert_eq!(fail_fault(&Fail::At(3, "b", "r"), &["a", "b"]).code, 515);
        assert_eq!(fail_fault(&Fail::At(3, "c", "r"), &["a", "b"]).code, 3);
    }

    #[cfg(feature = "std")]
    #[test]
    fn a_panic_gives_its_kind() {
        assert_eq!(
            finish(run(&[], || panic!("test panic")), core::ptr::null_mut()),
            RM_DIMENSIONAL_PANIC
        );
        let mut d = dirty();
        assert_eq!(finish(run(&[], || panic!("test panic")), &raw mut d), 4);
        assert_eq!(text(&d.field), "");
        assert_eq!(text(&d.reason), PANIC_REASON);
    }

    fn dirty() -> RmDimensionalErrorDetail {
        RmDimensionalErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [0x7f; 32],
            reason: [0x7f; 128],
        }
    }

    /// The text before the first 0; asserts that every later byte is 0 and the text is UTF-8.
    fn text(a: &[c_char]) -> String {
        let n = a.iter().position(|c| *c == 0).unwrap();
        assert!(a[n..].iter().all(|c| *c == 0));
        let bytes: Vec<u8> = a[..n].iter().map(|c| c.to_ne_bytes()[0]).collect();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn layout_of_the_detail() {
        use core::mem::{offset_of, size_of};
        type D = RmDimensionalErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        let offsets = [
            offset_of!(D, code),
            offset_of!(D, set),
            offset_of!(D, expected),
            offset_of!(D, found),
            offset_of!(D, index),
            offset_of!(D, expected_value),
            offset_of!(D, found_value),
            offset_of!(D, field),
            offset_of!(D, reason),
        ];
        assert_eq!(offsets, [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }

    #[test]
    fn details_of_error_calls() {
        let null = core::ptr::null_mut();
        let mut out = f64::from(UNSET);
        let mut out32 = UNSET;
        let mut d = dirty();
        // SAFETY: the pointers are null or point to live locals.
        let code = unsafe { rm_dimensional_reynolds(1.0, 1.0, 1.0, 0.0, &raw mut out, &raw mut d) };
        assert_eq!((code, d.code, d.set), (1025, 1025, 0));
        assert_eq!(text(&d.field), "mu");
        assert_eq!(text(&d.reason), "must be finite and greater than 0");
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        // SAFETY: as above.
        assert_eq!(
            unsafe { rm_dimensional_reynolds(1.0, 1.0, 1.0, 0.0, &raw mut out, null) },
            1025
        );

        let mut d = dirty();
        // SAFETY: as above.
        let code = unsafe { rm_dimensional_eckert_f32(1.0, 1.0, 0.0, &raw mut out32, &raw mut d) };
        assert_eq!(code, 769);
        assert_eq!(
            (text(&d.field).as_str(), text(&d.reason).as_str()),
            ("dt", "must not be 0")
        );
        // SAFETY: as above.
        assert_eq!(
            unsafe { rm_dimensional_eckert(1.0, 1.0, 0.0, &raw mut out, &raw mut d) },
            769
        );

        let mut d = dirty();
        // SAFETY: as above.
        let code = unsafe {
            rm_dimensional_reynolds(f64::MAX, f64::MAX, 1.0, 1.0, &raw mut out, &raw mut d)
        };
        assert_eq!((code, d.code), (2, 2));
        assert_eq!(text(&d.field), "");
        assert_eq!(
            text(&d.reason),
            "the result is not a finite value of the type"
        );
        // SAFETY: as above.
        assert_eq!(
            unsafe { rm_dimensional_reynolds(f64::MAX, f64::MAX, 1.0, 1.0, &raw mut out, null) },
            2
        );

        for mu in [1.0, 0.0] {
            let mut d = dirty();
            // SAFETY: a null `out` is the case under test.
            let code = unsafe {
                rm_dimensional_reynolds(1.0, 1.0, 1.0, mu, core::ptr::null_mut::<f64>(), &raw mut d)
            };
            assert_eq!((code, d.code), (1283, 1283));
            assert_eq!(text(&d.field), "out");
            assert_eq!(text(&d.reason), "the pointer is null");
            // SAFETY: as above.
            assert_eq!(
                unsafe {
                    rm_dimensional_reynolds(1.0, 1.0, 1.0, mu, core::ptr::null_mut::<f64>(), null)
                },
                1283
            );
        }
        assert_eq!(out.to_bits(), f64::from(UNSET).to_bits());
        assert_eq!(out32.to_bits(), UNSET.to_bits());
    }

    #[test]
    fn success_clears_the_detail() {
        let mut out = 0.0_f64;
        let mut d = dirty();
        // SAFETY: the pointers point to live locals.
        assert_eq!(
            unsafe { rm_dimensional_reynolds(1.0, 1.0, 1.0, 1.0, &raw mut out, &raw mut d) },
            0
        );
        assert_eq!(d, RmDimensionalErrorDetail::ZERO);
        let mut out32 = 0.0_f32;
        let mut d = dirty();
        // SAFETY: as above.
        assert_eq!(
            unsafe { rm_dimensional_eckert_f32(1.0, 1.0, 1.0, &raw mut out32, &raw mut d) },
            0
        );
        assert_eq!(d, RmDimensionalErrorDetail::ZERO);
    }

    #[test]
    fn fault_of_errors() {
        let e = Error::InvalidInput {
            name: "divisor",
            reason: "must not be 0",
        };
        let d = fault_of(&e, &["num", "den", "out"]).detail();
        assert_eq!((d.code, d.set), (513, 0));
        assert_eq!(text(&d.field), "divisor");
        assert_eq!(text(&d.reason), "must not be 0");
        let reason = "an exact result does not fit in its integer type";
        let d = fault_of(&Error::NoValue { reason }, &["a"]).detail();
        assert_eq!((d.code, d.set), (2, 0));
        assert_eq!(text(&d.field), "");
        assert_eq!(text(&d.reason), reason);
    }

    #[test]
    fn text_copy_cuts_at_a_character() {
        let long = "a".repeat(40);
        let two = format!("{}é{}", "a".repeat(30), "b");
        for (input, want) in [
            ("a".repeat(31), 31),
            ("a".repeat(32), 31),
            (long, 31),
            (two, 30),
        ] {
            let mut field = [0; 32];
            copy_text(&mut field, &input);
            assert_eq!(text(&field).len(), want);
            assert_eq!(field[31], 0);
        }
    }

    #[test]
    fn threads_keep_their_own_details() {
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..4)
                .map(|i| {
                    s.spawn(move || {
                        let mut d = dirty();
                        let mut out = 0.0_f64;
                        let null = core::ptr::null_mut();
                        for _ in 0..200 {
                            // SAFETY: the pointers are null or point to live locals.
                            let code = unsafe {
                                match i {
                                    0 => rm_dimensional_reynolds(
                                        1.0,
                                        1.0,
                                        1.0,
                                        0.0,
                                        &raw mut out,
                                        &raw mut d,
                                    ),
                                    1 => rm_dimensional_eckert(
                                        1.0,
                                        1.0,
                                        0.0,
                                        &raw mut out,
                                        &raw mut d,
                                    ),
                                    2 => rm_dimensional_reynolds(
                                        1.0, 1.0, 1.0, 1.0, null, &raw mut d,
                                    ),
                                    _ => rm_dimensional_reynolds(
                                        f64::MAX,
                                        f64::MAX,
                                        1.0,
                                        1.0,
                                        &raw mut out,
                                        &raw mut d,
                                    ),
                                }
                            };
                            assert_eq!(code, d.code);
                        }
                        (d.code, text(&d.field))
                    })
                })
                .collect();
            let got: Vec<_> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
            let want = [(1025, "mu"), (769, "dt"), (1283, "out"), (2, "")];
            for (g, w) in got.iter().zip(want) {
                assert_eq!((g.0, g.1.as_str()), w);
            }
        });
    }

    #[test]
    fn fixed_functions() {
        let name = |code| {
            // SAFETY: the function gives a pointer to a static C text.
            unsafe { core::ffi::CStr::from_ptr(rm_dimensional_error_kind_name(code)) }
                .to_str()
                .unwrap()
                .to_owned()
        };
        assert_eq!(
            [
                rm_dimensional_error_kind(0),
                rm_dimensional_error_kind(2),
                rm_dimensional_error_kind(769)
            ],
            [0, 2, 1]
        );
        let names: Vec<_> = (0..6).map(name).collect();
        assert_eq!(
            names,
            [
                "ok",
                "invalid_input",
                "no_value",
                "null_pointer",
                "panic",
                "unknown_error"
            ]
        );
        assert_eq!(name(769), "invalid_input");
        assert_eq!(name(99), "unknown");
        // SAFETY: the function gives a pointer to a static C text.
        let v = unsafe { core::ffi::CStr::from_ptr(rm_dimensional_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_dimensional::VERSION);
    }
}
