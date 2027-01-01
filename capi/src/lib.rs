//! The C interface of `ricemath-dimensional`: stateless and without allocation.
//!
//! Each function that computes returns an `i32` code and writes its result through a caller
//! pointer. The code is 0 on success. Else it is `kind + 256 * (position + 1)`, where `position`
//! is the 0-based place of the argument in the C parameter list, or the kind alone when no
//! argument applies. The library keeps no state, so a caller may change the OS thread between two
//! calls. Scalar outputs change only on success; completed batches also write NaN rows on error.
//!
//! Each named number has a `double` function and a `float` function (suffix `_f32`).
#![cfg_attr(not(feature = "std"), no_std)]

mod number_forms;
pub use number_forms::*;

use core::ffi::c_char;
use ricemath_dimensional::{
    Dimension, Echelon, Error, Float, Fraction, catalog, convection, flow, forces, heat, mass,
    matrix, notation, nullspace, pi, uncertain::UncertainError,
};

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
    /// An input struct error at its C parameter.
    In(Error, &'static str),
    /// A kind at the C parameter with this name, and the reason.
    At(i32, &'static str, &'static str),
    /// A fault that is already complete.
    Ready(Fault),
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
        Fail::In(e, name) => {
            let mut fault = fault_of(e, names);
            fault.code = at(fault.code & 255, names.iter().position(|n| n == name));
            fault
        }
        Fail::Ready(fault) => *fault,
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
    (int32, $t:ty) => { i32 };
    (int64, $t:ty) => { i64 };
    (in_rational, $t:ty) => { *const RmDimensionalRational };
    (out_rational, $t:ty) => { *mut RmDimensionalRational };
    (out_number, $t:ty) => { *mut RmDimensionalNumber };
    (in_text, $t:ty) => { *const c_char };
    (out_text, $t:ty) => { *mut c_char };
    (value, $t:ty) => { $t };
    (out, $t:ty) => { *mut $t };
    (in_values, $t:ty) => { *const $t };
    (size, $t:ty) => { usize };
    (in_i64, $t:ty) => { *const i64 };
    (in_size, $t:ty) => { *const usize };
    (out_size, $t:ty) => { *mut usize };
    (in_dimension, $t:ty) => { *const RmDimensionalDimension };
    (out_dimension, $t:ty) => { *mut RmDimensionalDimension };
    (out_echelon, $t:ty) => { *mut RmDimensionalEchelon };
    (out_int_rows, $t:ty) => { *mut [i64; RM_DIMENSIONAL_MAX_VARIABLES] };
    (out_rational_rows, $t:ty) => { *mut [RmDimensionalRational; RM_DIMENSIONAL_MAX_VARIABLES] };
}

/// Whether an argument is a null pointer; a value is never one.
macro_rules! is_null {
    (int32, $arg:ident) => {
        false
    };
    (int64, $arg:ident) => {
        false
    };
    (value, $arg:ident) => {
        false
    };
    (size, $arg:ident) => {
        false
    };
    ($kind:ident, $arg:ident) => {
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

/// Export a checked batch boundary with no allocation and no escaping unwind.
macro_rules! export_batch {
    ($doc:literal, $name:ident, $core:path, ($( $arg:ident: $len:ident ),+)) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Inputs must be aligned and readable for their lengths. Outputs must be aligned,
        /// writable for their lengths, and overlap no input or other output. detail may be
        /// null; all other pointers must be non-null, even for length zero.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: *const f64, $len: usize,)+ out: *mut f64,
            out_len: usize, out_index: *mut usize, detail: *mut RmDimensionalErrorDetail) -> i32 {
            let names = &[$(stringify!($arg), stringify!($len),)+ "out", "out_len", "out_index"];
            let result = run(names, || {
                $(if $arg.is_null() {
                    return Err(Fail::At(RM_DIMENSIONAL_NULL_POINTER, stringify!($arg), "the pointer is null"));
                })+
                if out.is_null() {
                    return Err(Fail::At(RM_DIMENSIONAL_NULL_POINTER, "out", "the pointer is null"));
                }
                if out_index.is_null() {
                    return Err(Fail::At(RM_DIMENSIONAL_NULL_POINTER, "out_index", "the pointer is null"));
                }
                if out_len > (isize::MAX as usize) / core::mem::size_of::<f64>() {
                    return Err(Fail::At(RM_DIMENSIONAL_INVALID_INPUT, "out_len", "length exceeds the addressable slice"));
                }
                $(if $len != out_len {
                    return Err(Fail::At(RM_DIMENSIONAL_INVALID_INPUT, stringify!($len), "length differs from the result slice"));
                })+
                // SAFETY: all pointers are non-null, lengths fit, and the caller provides
                // aligned readable inputs and a disjoint writable result of the stated lengths.
                let first = unsafe {
                    $core($(core::slice::from_raw_parts($arg, $len),)+
                        core::slice::from_raw_parts_mut(out, out_len))
                }.map_err(Fail::Core)?;
                // SAFETY: the caller provides a separate writable index, checked non-null.
                unsafe { put(out_index, first.map_or(usize::MAX, |(index, _)| index)) };
                first.map_or(Ok(()), |(_, error)| Err(Fail::Core(error)))
            });
            finish(result, detail)
        }
    };
}

// C group: Batch f64 calls. Each input has its own length; all must equal out_len.
export_batch!("Batch reynolds: scalar bits per row, NaN on error, first failing index or `SIZE_MAX`.", rm_dimensional_reynolds_batch, ricemath_dimensional::batch::reynolds_batch, (rho: rho_len, v: v_len, l: l_len, mu: mu_len));
export_batch!("Batch mach: scalar bits per row, NaN on error, first failing index or `SIZE_MAX`.", rm_dimensional_mach_batch, ricemath_dimensional::batch::mach_batch, (v: v_len, c: c_len));
export_batch!("Batch prandtl: scalar bits per row, NaN on error, first failing index or `SIZE_MAX`.", rm_dimensional_prandtl_batch, ricemath_dimensional::batch::prandtl_batch, (cp: cp_len, mu: mu_len, k: k_len));
export_batch!("Batch nusselt: scalar bits per row, NaN on error, first failing index or `SIZE_MAX`.", rm_dimensional_nusselt_batch, ricemath_dimensional::batch::nusselt_batch, (h: h_len, l: l_len, k: k_len));

/// The C parameter names of every propagation export, in order.
const PROPAGATE_NAMES: &[&str] = &[
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_note",
    "out_grad",
];

/// The position of a name in `PROPAGATE_NAMES`.
fn propagate_position(name: &str) -> Option<usize> {
    PROPAGATE_NAMES.iter().position(|n| *n == name)
}

/// A fault at a propagation parameter.
fn propagate_fault(kind: i32, name: &'static str, reason: &'static str) -> Fault {
    Fault {
        code: at(kind, propagate_position(name)),
        field: name,
        reason,
    }
}

/// The result of a propagation, held until every check has passed.
struct Staged<const N: usize> {
    value: f64,
    std_dev: f64,
    note: i32,
    gradient: [f64; N],
}

/// The fault of an uncertainty error; `inputs` are the plain input names in order.
fn uncertain_fault(e: &UncertainError, inputs: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => propagate_fault(
            RM_DIMENSIONAL_BAD_STD_DEV,
            "std_dev",
            "a standard deviation is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { .. } => propagate_fault(
            RM_DIMENSIONAL_BAD_CORRELATION,
            "corr",
            "the correlation matrix is not valid",
        ),
        UncertainError::Unavailable(u) => Fault {
            code: RM_DIMENSIONAL_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(plain) => fault_of(plain, inputs),
        _ => Fault {
            code: RM_DIMENSIONAL_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// The core propagation function of `N` inputs, at `f64`.
type Core<const N: usize> =
    fn(
        [f64; N],
        [f64; N],
        Option<[[f64; N]; N]>,
    ) -> Result<ricemath_dimensional::uncertain::Propagated<f64, N>, UncertainError>;

/// The output pointers of a propagation: value, deviation, note and gradient (null if absent).
type Outputs = (*mut f64, *mut f64, *mut i32, *mut f64);

/// The body of a propagation export with `N` inputs: reads, computes, stages and then writes.
///
/// # Safety
///
/// `value` and `std_dev` hold `N` doubles, `matrix` is null or holds `N * N` doubles,
/// `out.3` is null or has room for `N` doubles, and the other outputs are valid for one write.
/// No pointer is null except `matrix` and `out.3`.
unsafe fn propagate_body<const N: usize>(
    inputs: &[&str],
    function: Core<N>,
    value: *const f64,
    std_dev: *const f64,
    matrix: *const f64,
    out: Outputs,
) -> Result<(), Fail> {
    // SAFETY: the caller gives `N` readable doubles at `value`; `[f64; N]` has the alignment of `f64`.
    let values = unsafe { value.cast::<[f64; N]>().read() };
    // SAFETY: the caller gives `N` readable doubles at `std_dev`.
    let deviations = unsafe { std_dev.cast::<[f64; N]>().read() };
    let correlation = if matrix.is_null() {
        None
    } else {
        // SAFETY: a non-null `matrix` holds `N * N` readable doubles in row-major order.
        Some(unsafe { matrix.cast::<[[f64; N]; N]>().read() })
    };
    let result = function(values, deviations, correlation)
        .map_err(|e| Fail::Ready(uncertain_fault(&e, inputs)))?;
    let note = result.output.warning.map_or(0, |w| {
        let place = inputs.iter().position(|n| *n == w.input).unwrap_or(0);
        RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256 * i32::try_from(place + 1).unwrap_or(0)
    });
    let staged = Staged::<N> {
        value: result.output.value,
        std_dev: result.output.std_dev,
        note,
        gradient: result.gradient,
    };
    // SAFETY: nothing fails after this point; the caller gives valid output pointers.
    unsafe { out.0.write(staged.value) };
    // SAFETY: as above.
    unsafe { out.1.write(staged.std_dev) };
    // SAFETY: as above.
    unsafe { out.2.write(staged.note) };
    if !out.3.is_null() {
        // SAFETY: a non-null `out.3` has room for `N` doubles.
        unsafe { out.3.cast::<[f64; N]>().write(staged.gradient) };
    }
    Ok(())
}

/// The kind of a near-limit note.
const RM_DIMENSIONAL_NOTE_NEAR_LIMIT: i32 = 1;
/// A standard deviation is negative, infinite or NaN.
const RM_DIMENSIONAL_BAD_STD_DEV: i32 = 6;
/// The correlation matrix is not valid.
const RM_DIMENSIONAL_BAD_CORRELATION: i32 = 7;
/// No valid linear uncertainty exists.
const RM_DIMENSIONAL_UNAVAILABLE: i32 = 8;

/// One exported propagation function.
macro_rules! propagate_export {
    ($doc:literal, $name:ident, $core:path, $n:literal, [$($input:literal),+]) => {
        #[doc = $doc]
        ///
        /// `value` and `std_dev` hold the inputs in plain order. `corr` is null (independent
        /// inputs) or a row-major matrix. `out_grad` is null or receives the gradient.
        ///
        /// # Safety
        ///
        /// `value` and `std_dev` are valid for reads of the input count, `corr` is null or valid
        /// for reads of its square, `out_grad` is null or valid for writes of the input count,
        /// the other outputs are valid for one write, and `detail` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const f64,
            std_dev: *const f64,
            corr: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmDimensionalErrorDetail,
        ) -> i32 {
            let required = [
                value.is_null(),
                std_dev.is_null(),
                false,
                out_value.is_null(),
                out_std_dev.is_null(),
                out_note.is_null(),
                false,
            ];
            if let Some(i) = required.iter().position(|null| *null) {
                let name = PROPAGATE_NAMES.get(i).copied().unwrap_or("");
                let fault = propagate_fault(RM_DIMENSIONAL_NULL_POINTER, name, "the pointer is null");
                return finish(Err(fault), detail);
            }
            let inputs: &[&str] = &[$($input),+];
            // SAFETY: no required pointer is null, and the caller keeps the rules of `# Safety`.
            let result = run(PROPAGATE_NAMES, || unsafe {
                propagate_body::<$n>(
                    inputs,
                    $core,
                    value,
                    std_dev,
                    corr,
                    (out_value, out_std_dev, out_note, out_grad),
                )
            });
            finish(result, detail)
        }
    };
}

propagate_export!(
    "Propagates input uncertainty through `reynolds`.",
    rm_dimensional_reynolds_propagate,
    flow::reynolds_propagate::<f64>,
    4,
    ["rho", "v", "l", "mu"]
);
propagate_export!(
    "Propagates input uncertainty through `reynolds_kinematic`.",
    rm_dimensional_reynolds_kinematic_propagate,
    flow::reynolds_kinematic_propagate::<f64>,
    3,
    ["v", "l", "nu"]
);
propagate_export!(
    "Propagates input uncertainty through `mach`.",
    rm_dimensional_mach_propagate,
    flow::mach_propagate::<f64>,
    2,
    ["v", "c"]
);
propagate_export!(
    "Propagates input uncertainty through `froude`.",
    rm_dimensional_froude_propagate,
    flow::froude_propagate::<f64>,
    3,
    ["v", "g", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `euler`.",
    rm_dimensional_euler_propagate,
    flow::euler_propagate::<f64>,
    3,
    ["dp", "rho", "v"]
);
propagate_export!(
    "Propagates input uncertainty through `strouhal`.",
    rm_dimensional_strouhal_propagate,
    forces::strouhal_propagate::<f64>,
    3,
    ["f", "l", "v"]
);
propagate_export!(
    "Propagates input uncertainty through `knudsen`.",
    rm_dimensional_knudsen_propagate,
    forces::knudsen_propagate::<f64>,
    2,
    ["lambda", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `weber`.",
    rm_dimensional_weber_propagate,
    forces::weber_propagate::<f64>,
    4,
    ["rho", "v", "l", "sigma"]
);
propagate_export!(
    "Propagates input uncertainty through `capillary`.",
    rm_dimensional_capillary_propagate,
    forces::capillary_propagate::<f64>,
    3,
    ["mu", "v", "sigma"]
);
propagate_export!(
    "Propagates input uncertainty through `bond`.",
    rm_dimensional_bond_propagate,
    forces::bond_propagate::<f64>,
    4,
    ["drho", "g", "l", "sigma"]
);
propagate_export!(
    "Propagates input uncertainty through `prandtl`.",
    rm_dimensional_prandtl_propagate,
    heat::prandtl_propagate::<f64>,
    3,
    ["cp", "mu", "k"]
);
propagate_export!(
    "Propagates input uncertainty through `nusselt`.",
    rm_dimensional_nusselt_propagate,
    heat::nusselt_propagate::<f64>,
    3,
    ["h", "l", "k"]
);
propagate_export!(
    "Propagates input uncertainty through `biot`.",
    rm_dimensional_biot_propagate,
    heat::biot_propagate::<f64>,
    3,
    ["h", "l", "k"]
);
propagate_export!(
    "Propagates input uncertainty through `peclet`.",
    rm_dimensional_peclet_propagate,
    heat::peclet_propagate::<f64>,
    3,
    ["v", "l", "alpha"]
);
propagate_export!(
    "Propagates input uncertainty through `stanton`.",
    rm_dimensional_stanton_propagate,
    heat::stanton_propagate::<f64>,
    4,
    ["h", "rho", "v", "cp"]
);
propagate_export!(
    "Propagates input uncertainty through `fourier`.",
    rm_dimensional_fourier_propagate,
    heat::fourier_propagate::<f64>,
    3,
    ["alpha", "t", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `schmidt`.",
    rm_dimensional_schmidt_propagate,
    mass::schmidt_propagate::<f64>,
    2,
    ["nu", "d"]
);
propagate_export!(
    "Propagates input uncertainty through `sherwood`.",
    rm_dimensional_sherwood_propagate,
    mass::sherwood_propagate::<f64>,
    3,
    ["hm", "l", "d"]
);
propagate_export!(
    "Propagates input uncertainty through `lewis`.",
    rm_dimensional_lewis_propagate,
    mass::lewis_propagate::<f64>,
    2,
    ["alpha", "d"]
);
propagate_export!(
    "Propagates input uncertainty through `mass_peclet`.",
    rm_dimensional_mass_peclet_propagate,
    mass::mass_peclet_propagate::<f64>,
    3,
    ["v", "l", "d"]
);
propagate_export!(
    "Propagates input uncertainty through `grashof`.",
    rm_dimensional_grashof_propagate,
    convection::grashof_propagate::<f64>,
    5,
    ["g", "beta", "dt", "l", "nu"]
);
propagate_export!(
    "Propagates input uncertainty through `rayleigh`.",
    rm_dimensional_rayleigh_propagate,
    convection::rayleigh_propagate::<f64>,
    6,
    ["g", "beta", "dt", "l", "nu", "alpha"]
);
propagate_export!(
    "Propagates input uncertainty through `richardson`.",
    rm_dimensional_richardson_propagate,
    convection::richardson_propagate::<f64>,
    5,
    ["g", "beta", "dt", "l", "v"]
);
propagate_export!(
    "Propagates input uncertainty through `eckert`.",
    rm_dimensional_eckert_propagate,
    convection::eckert_propagate::<f64>,
    3,
    ["v", "cp", "dt"]
);
propagate_export!(
    "Propagates input uncertainty through `archimedes`.",
    rm_dimensional_archimedes_propagate,
    forces::archimedes_propagate::<f64>,
    5,
    ["rho", "drho", "g", "l", "mu"]
);
propagate_export!(
    "Propagates input uncertainty through `galilei`.",
    rm_dimensional_galilei_propagate,
    forces::galilei_propagate::<f64>,
    3,
    ["g", "l", "nu"]
);
propagate_export!(
    "Propagates input uncertainty through `morton`.",
    rm_dimensional_morton_propagate,
    forces::morton_propagate::<f64>,
    5,
    ["g", "mu", "drho", "rho", "sigma"]
);
propagate_export!(
    "Propagates input uncertainty through `ohnesorge`.",
    rm_dimensional_ohnesorge_propagate,
    forces::ohnesorge_propagate::<f64>,
    4,
    ["mu", "rho", "sigma", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `dean`.",
    rm_dimensional_dean_propagate,
    forces::dean_propagate::<f64>,
    5,
    ["rho", "v", "d", "mu", "dc"]
);
propagate_export!(
    "Propagates input uncertainty through `rossby`.",
    rm_dimensional_rossby_propagate,
    forces::rossby_propagate::<f64>,
    3,
    ["v", "f", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `ekman`.",
    rm_dimensional_ekman_propagate,
    forces::ekman_propagate::<f64>,
    3,
    ["nu", "f", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `cauchy`.",
    rm_dimensional_cauchy_propagate,
    forces::cauchy_propagate::<f64>,
    3,
    ["rho", "v", "k_bulk"]
);
propagate_export!(
    "Propagates input uncertainty through `stokes_number`.",
    rm_dimensional_stokes_number_propagate,
    forces::stokes_number_propagate::<f64>,
    3,
    ["tau", "v", "l"]
);
propagate_export!(
    "Propagates input uncertainty through `hartmann`.",
    rm_dimensional_hartmann_propagate,
    forces::hartmann_propagate::<f64>,
    4,
    ["b", "l", "sigma_e", "mu"]
);
propagate_export!(
    "Propagates input uncertainty through `jakob`.",
    rm_dimensional_jakob_propagate,
    heat::jakob_propagate::<f64>,
    3,
    ["cp", "dt", "h_fg"]
);
propagate_export!(
    "Propagates input uncertainty through `stefan`.",
    rm_dimensional_stefan_propagate,
    heat::stefan_propagate::<f64>,
    3,
    ["cp", "dt", "l_f"]
);
propagate_export!(
    "Propagates input uncertainty through `graetz`.",
    rm_dimensional_graetz_propagate,
    heat::graetz_propagate::<f64>,
    4,
    ["v", "d", "x", "alpha"]
);
propagate_export!(
    "Propagates input uncertainty through `boiling`.",
    rm_dimensional_boiling_propagate,
    heat::boiling_propagate::<f64>,
    3,
    ["q", "mass_flux", "h_fg"]
);
propagate_export!(
    "Propagates input uncertainty through `damkohler`.",
    rm_dimensional_damkohler_propagate,
    mass::damkohler_propagate::<f64>,
    3,
    ["k", "l", "v"]
);
propagate_export!(
    "Propagates input uncertainty through `thiele_modulus`.",
    rm_dimensional_thiele_modulus_propagate,
    mass::thiele_modulus_propagate::<f64>,
    3,
    ["l", "k", "d"]
);
propagate_export!(
    "Propagates input uncertainty through `mass_stanton`.",
    rm_dimensional_mass_stanton_propagate,
    mass::mass_stanton_propagate::<f64>,
    2,
    ["hm", "v"]
);
propagate_export!(
    "Propagates input uncertainty through `mass_biot`.",
    rm_dimensional_mass_biot_propagate,
    mass::mass_biot_propagate::<f64>,
    3,
    ["hm", "l", "d"]
);

/// The count of base quantities.
pub const RM_DIMENSIONAL_BASE_COUNT: usize = ricemath_dimensional::BASE_COUNT;
/// The greatest count of variables.
pub const RM_DIMENSIONAL_MAX_VARIABLES: usize = ricemath_dimensional::MAX_VARIABLES;

/// A dimension: the exponents of `M L T I Theta N J`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDimensionalDimension {
    /// The exponents of the 7 base quantities.
    pub exponents: [i32; RM_DIMENSIONAL_BASE_COUNT],
}

/// An exact fraction.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDimensionalRational {
    /// The numerator.
    pub num: i64,
    /// The denominator (1 or more).
    pub den: i64,
}

/// The reduced dimension matrix of a variable set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDimensionalEchelon {
    /// The entries; row `r` is a base quantity, column `c` a variable; unused entries are 0/1.
    pub entries: [[RmDimensionalRational; RM_DIMENSIONAL_MAX_VARIABLES]; RM_DIMENSIONAL_BASE_COUNT],
    /// The `rank` pivot column indexes, then 0.
    pub pivots: [i32; RM_DIMENSIONAL_BASE_COUNT],
    /// The rank.
    pub rank: i32,
    /// The count of variables.
    pub variables: i32,
}

/// The core dimension of the C struct `d`.
#[must_use]
pub fn dimension(d: &RmDimensionalDimension) -> Dimension {
    Dimension {
        exponents: d.exponents,
    }
}

/// The C struct of the core dimension `d`.
#[must_use]
pub fn dimension_of(d: &Dimension) -> RmDimensionalDimension {
    RmDimensionalDimension {
        exponents: d.exponents,
    }
}

/// The C struct of the core fraction `r`.
#[must_use]
pub fn rational_of(r: &Fraction) -> RmDimensionalRational {
    RmDimensionalRational {
        num: i64::try_from(r.numer()).unwrap_or(i64::MAX),
        den: i64::try_from(r.denom()).unwrap_or(i64::MAX),
    }
}

/// The C struct of the core echelon form `e`.
#[must_use]
pub fn echelon_of(e: &Echelon) -> RmDimensionalEchelon {
    let cell = |r, c| rational_of(&e.entry(r, c));
    let pivot = |i| {
        e.pivots()
            .get(i)
            .map_or(0, |p| i32::try_from(*p).unwrap_or_default())
    };
    RmDimensionalEchelon {
        entries: core::array::from_fn(|r| core::array::from_fn(|c| cell(r, c))),
        pivots: core::array::from_fn(pivot),
        rank: i32::try_from(e.rank()).unwrap_or_default(),
        variables: i32::try_from(e.variables()).unwrap_or_default(),
    }
}

// Runs `f` on the first `min(len, 17)` variables, so that the core refuses 0 and more than 16.
// The caller keeps `vars` valid for reads of `min(len, 17)` structs.
unsafe fn with_vars<T>(
    vars: *const RmDimensionalDimension,
    len: usize,
    f: impl FnOnce(&[Dimension]) -> Result<T, Error>,
) -> Result<T, Fail> {
    let n = len.min(RM_DIMENSIONAL_MAX_VARIABLES + 1);
    let mut list = [Dimension::DIMENSIONLESS; RM_DIMENSIONAL_MAX_VARIABLES + 1];
    for (i, slot) in list.iter_mut().take(n).enumerate() {
        // SAFETY: the caller gives `n` readable structs.
        *slot = dimension(unsafe { &*vars.wrapping_add(i) });
    }
    f(list.get(..n).unwrap_or_default()).map_err(Fail::Core)
}

// Writes the first `count` of `rows` to `out`, then `count` to `out_count`; both are valid.
unsafe fn emit<T: Copy>(out: *mut T, rows: &[T], count: usize, out_count: *mut usize) {
    for (i, row) in rows.iter().take(count).enumerate() {
        // SAFETY: `count <= out_len`, and the caller gives `out_len` slots.
        unsafe { put(out.wrapping_add(i), *row) };
    }
    // SAFETY: `out_count` is not null.
    unsafe { put(out_count, count) };
}

type Vars = *const RmDimensionalDimension;
type Row<T> = [T; RM_DIMENSIONAL_MAX_VARIABLES];
type R = Result<(), Fail>;
type Dm = RmDimensionalDimension;
type Rv = RmDimensionalRational;

unsafe fn echelon_form(v: Vars, n: usize, o: *mut RmDimensionalEchelon) -> R {
    // SAFETY: the export keeps the rules of its `# Safety`.
    let e = unsafe { with_vars(v, n, Echelon::new)? };
    // SAFETY: `o` is not null.
    unsafe { put(o, echelon_of(&e)) };
    Ok(())
}

unsafe fn rank(v: Vars, n: usize, o: *mut usize) -> R {
    // SAFETY: as above.
    let r = unsafe { with_vars(v, n, matrix::rank)? };
    // SAFETY: `o` is not null.
    unsafe { put(o, r) };
    Ok(())
}

unsafe fn product_dimension(v: Vars, n: usize, e: *const i64, en: usize, o: *mut Dm) -> R {
    // SAFETY: `e` is not null and the caller gives `en` entries.
    let exps = unsafe { core::slice::from_raw_parts(e, en) };
    // SAFETY: as above.
    let d = unsafe { with_vars(v, n, |v| matrix::product_dimension(v, exps))? };
    // SAFETY: `o` is not null.
    unsafe { put(o, dimension_of(&d)) };
    Ok(())
}

unsafe fn nullspace_basis(v: Vars, n: usize, o: *mut Row<i64>, ol: usize, oc: *mut usize) -> R {
    let mut rows = [[0_i64; RM_DIMENSIONAL_MAX_VARIABLES]; RM_DIMENSIONAL_MAX_VARIABLES];
    let cap = rows
        .get_mut(..ol.min(RM_DIMENSIONAL_MAX_VARIABLES))
        .unwrap_or_default();
    // SAFETY: as above.
    let count = unsafe { with_vars(v, n, |v| nullspace::nullspace_basis(v, cap))? };
    // SAFETY: `count <= ol`; `oc` is not null.
    unsafe { emit(o, &rows, count, oc) };
    Ok(())
}

unsafe fn default_repeating(v: Vars, n: usize, o: *mut usize, ol: usize, oc: *mut usize) -> R {
    let mut idx = [0_usize; RM_DIMENSIONAL_BASE_COUNT];
    let cap = idx
        .get_mut(..ol.min(RM_DIMENSIONAL_BASE_COUNT))
        .unwrap_or_default();
    // SAFETY: as above.
    let count = unsafe { with_vars(v, n, |v| pi::default_repeating(v, cap))? };
    // SAFETY: `count <= ol`; `oc` is not null.
    unsafe { emit(o, &idx, count, oc) };
    Ok(())
}

#[rustfmt::skip]
unsafe fn pi_groups(v: Vars, n: usize, r: *const usize, rn: usize, o: *mut Row<Rv>, ol: usize, oc: *mut usize) -> R {
    // SAFETY: `r` is not null and the caller gives `rn` entries.
    let rep = unsafe { core::slice::from_raw_parts(r, rn) };
    let mut rows = [[Fraction::ZERO; RM_DIMENSIONAL_MAX_VARIABLES]; RM_DIMENSIONAL_MAX_VARIABLES];
    let cap = rows
        .get_mut(..ol.min(RM_DIMENSIONAL_MAX_VARIABLES))
        .unwrap_or_default();
    // SAFETY: as above.
    let count = unsafe { with_vars(v, n, |v| pi::pi_groups(v, rep, cap))? };
    let c_rows = rows.map(|row| row.map(|x| rational_of(&x)));
    // SAFETY: `count <= ol`; `oc` is not null.
    unsafe { emit(o, &c_rows, count, oc) };
    Ok(())
}

export_one!("The reduced dimension matrix of `vars`.", rm_dimensional_echelon_form, f64, echelon_form, (vars: in_dimension, vars_len: size, out: out_echelon));
export_one!("The rank of the dimension matrix of `vars`.", rm_dimensional_rank, f64, rank, (vars: in_dimension, vars_len: size, out: out_size));
export_one!("The dimension of the product of `vars` with `exponents`.", rm_dimensional_product_dimension, f64, product_dimension, (vars: in_dimension, vars_len: size, exponents: in_i64, exponents_len: size, out: out_dimension));
export_one!("An integer basis of the nullspace; `out_len` counts rows.", rm_dimensional_nullspace_basis, f64, nullspace_basis, (vars: in_dimension, vars_len: size, out: out_int_rows, out_len: size, out_count: out_size));
export_one!("The default repeating variable indexes.", rm_dimensional_default_repeating, f64, default_repeating, (vars: in_dimension, vars_len: size, out: out_size, out_len: size, out_count: out_size));
export_one!("The pi groups for a repeating set; `out_len` counts rows.", rm_dimensional_pi_groups, f64, pi_groups, (vars: in_dimension, vars_len: size, repeating: in_size, repeating_len: size, out: out_rational_rows, out_len: size, out_count: out_size));

/// Capacity of a dimension text, including its final 0 byte.
pub const RM_DIMENSIONAL_TEXT_SIZE: usize = 99;
/// Capacity of the factor array of a named number.
pub const RM_DIMENSIONAL_MAX_FACTORS: usize = 6;

/// A factor of a named number; its name ends with a 0 byte.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDimensionalFactor {
    /// The dimension of the factor.
    pub dimension: RmDimensionalDimension,
    /// The numerator of its power.
    pub exponent: i32,
    /// The argument name, followed by 0 bytes.
    pub name: [c_char; 8],
}

/// A named number; every text ends with 0 and unused factors are all 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDimensionalNumber {
    /// The case-sensitive symbol.
    pub symbol: [c_char; 8],
    /// The name of the number.
    pub name: [c_char; 32],
    /// The computing function name.
    pub function: [c_char; 16],
    /// The defining formula.
    pub definition: [c_char; 32],
    /// The common denominator of the factor powers.
    pub denominator: i32,
    /// The number of used factors.
    pub factor_count: i32,
    /// The factors, followed by zero structs.
    pub factors: [RmDimensionalFactor; RM_DIMENSIONAL_MAX_FACTORS],
}

/// Reduces a C fraction, accepting negative denominators.
///
/// # Errors
/// Returns the error of `Fraction::new`.
pub fn rational(r: &RmDimensionalRational) -> Result<Fraction, Error> {
    if r.den == 0 {
        return Err(Error::InvalidInput {
            name: "divisor",
            reason: "must not be 0",
        });
    }
    fit(Fraction::new(i128::from(r.num), i128::from(r.den)))
}

/// The one check of the `i64` limit of the C struct: a result that does not fit is `NoValue`.
fn fit(value: Option<Fraction>) -> Result<Fraction, Error> {
    const NO_FIT: Error = Error::NoValue {
        reason: "an exact result does not fit in its integer type",
    };
    let f = value.ok_or(NO_FIT)?;
    i64::try_from(f.numer()).map_err(|_| NO_FIT)?;
    i64::try_from(f.denom()).map_err(|_| NO_FIT)?;
    Ok(f)
}

fn fraction_add(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    fit(a.checked_add(b))
}
fn fraction_sub(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    fit(a.checked_sub(b))
}
fn fraction_mul(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    fit(a.checked_mul(b))
}
fn fraction_div(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    if b.is_zero() {
        return Err(Error::InvalidInput {
            name: "divisor",
            reason: "must not be 0",
        });
    }
    fit(a.checked_div(b))
}

/// Copies a whole text, including its final 0 byte, or refuses it.
fn whole_text<const N: usize>(text: &str) -> Option<[c_char; N]> {
    if text.len() >= N {
        return None;
    }
    let mut out = [0; N];
    for (d, b) in out.iter_mut().zip(text.bytes()) {
        *d = c_char::from_ne_bytes([b]);
    }
    Some(out)
}

/// Converts a catalog entry without cutting any text or factors.
#[must_use]
pub fn number_of(n: &catalog::Number) -> Option<RmDimensionalNumber> {
    if n.factors.len() > RM_DIMENSIONAL_MAX_FACTORS {
        return None;
    }
    let zero = RmDimensionalFactor {
        dimension: dimension_of(&Dimension::DIMENSIONLESS),
        exponent: 0,
        name: [0; 8],
    };
    let mut factors = [zero; RM_DIMENSIONAL_MAX_FACTORS];
    for (dst, f) in factors.iter_mut().zip(n.factors) {
        *dst = RmDimensionalFactor {
            dimension: dimension_of(&f.dimension),
            exponent: f.exponent,
            name: whole_text(f.name)?,
        };
    }
    Some(RmDimensionalNumber {
        symbol: whole_text(n.symbol)?,
        name: whole_text(n.name)?,
        function: whole_text(n.function)?,
        definition: whole_text(n.definition)?,
        denominator: n.denominator,
        factor_count: i32::try_from(n.factors.len()).ok()?,
        factors,
    })
}

/// Reads an operand before any output write; all pointers are valid for the stated access.
macro_rules! binary {
    ($adapter:ident, $t:ty, $convert:expr, $of:ident, $op:expr) => {
        unsafe fn $adapter(a: *const $t, b: *const $t, out: *mut $t) -> R {
            let read = $convert;
            // SAFETY: the export checked nulls; the caller gives readable structs.
            let a = read(unsafe { &*a }).map_err(|e| Fail::In(e, "a"))?;
            // SAFETY: as above; neither input is borrowed when the output is written.
            let b = read(unsafe { &*b }).map_err(|e| Fail::In(e, "b"))?;
            let value = ($op)(a, b).map_err(Fail::Core)?;
            // SAFETY: the caller gives one writable output struct, possibly an input.
            unsafe { put(out, $of(&value)) };
            Ok(())
        }
    };
}
binary!(
    dimension_product,
    Dm,
    |d| Ok::<_, Error>(dimension(d)),
    dimension_of,
    Dimension::product
);
binary!(
    dimension_quotient,
    Dm,
    |d| Ok::<_, Error>(dimension(d)),
    dimension_of,
    Dimension::quotient
);
binary!(rational_add, Rv, rational, rational_of, fraction_add);
binary!(rational_sub, Rv, rational, rational_of, fraction_sub);
binary!(rational_mul, Rv, rational, rational_of, fraction_mul);
binary!(rational_div, Rv, rational, rational_of, fraction_div);

unsafe fn dimension_power(a: *const Dm, k: i32, out: *mut Dm) -> R {
    // SAFETY: the caller gives a readable input struct.
    let value = dimension(unsafe { &*a }).power(k).map_err(Fail::Core)?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { put(out, dimension_of(&value)) };
    Ok(())
}
unsafe fn rational_new(num: i64, den: i64, out: *mut Rv) -> R {
    let value = rational(&RmDimensionalRational { num, den }).map_err(Fail::Core)?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { put(out, rational_of(&value)) };
    Ok(())
}
unsafe fn rational_neg(a: *const Rv, out: *mut Rv) -> R {
    // SAFETY: the caller gives a readable input struct.
    let a = rational(unsafe { &*a }).map_err(|e| Fail::In(e, "a"))?;
    let value = fit(a.checked_neg()).map_err(Fail::Core)?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { put(out, rational_of(&value)) };
    Ok(())
}
unsafe fn format_dimension(d: *const Dm, buf: *mut c_char, len: usize, text_len: *mut usize) -> R {
    let mut tmp = [0; RM_DIMENSIONAL_TEXT_SIZE - 1];
    let cap = len.saturating_sub(1).min(tmp.len());
    // SAFETY: the caller gives a readable dimension.
    let d = dimension(unsafe { &*d });
    let text = notation::format_dimension(d, tmp.get_mut(..cap).unwrap_or_default())
        .map_err(Fail::Core)?;
    for (i, b) in text.bytes().chain(core::iter::once(0)).enumerate() {
        // SAFETY: formatting succeeded, so text and its terminator fit in the caller buffer.
        unsafe { put(buf.wrapping_add(i), c_char::from_ne_bytes([b])) };
    }
    // SAFETY: the caller gives a writable length.
    unsafe { put(text_len, text.len()) };
    Ok(())
}
/// Reads bytes of the given length; the caller gives a readable non-null pointer.
unsafe fn input_text<'a>(
    p: *const c_char,
    len: usize,
    name: &'static str,
) -> Result<&'a str, Fail> {
    // SAFETY: the caller guarantees the bytes stay valid for the returned borrow.
    let bytes = unsafe { core::slice::from_raw_parts(p.cast(), len) };
    core::str::from_utf8(bytes).map_err(|_| {
        Fail::At(
            RM_DIMENSIONAL_INVALID_INPUT,
            name,
            "the text is not valid UTF-8",
        )
    })
}
unsafe fn parse_dimension(text: *const c_char, len: usize, out: *mut Dm) -> R {
    // SAFETY: the caller gives `len` readable bytes.
    let text = unsafe { input_text(text, len, "text")? };
    let value = notation::parse_dimension(text).map_err(Fail::Core)?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { put(out, dimension_of(&value)) };
    Ok(())
}
unsafe fn emit_number(n: &catalog::Number, out: *mut RmDimensionalNumber) -> R {
    let value = number_of(n).ok_or(Fail::At(
        RM_DIMENSIONAL_UNKNOWN_ERROR,
        "",
        "the catalog entry does not fit the struct",
    ))?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { put(out, value) };
    Ok(())
}
unsafe fn catalog_entry(index: usize, out: *mut RmDimensionalNumber) -> R {
    let n = catalog().get(index).ok_or(Fail::At(
        RM_DIMENSIONAL_INVALID_INPUT,
        "index",
        "the index is not less than the catalog length",
    ))?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { emit_number(n, out) }
}
unsafe fn find(symbol: *const c_char, len: usize, out: *mut RmDimensionalNumber) -> R {
    // SAFETY: the caller gives `len` readable bytes.
    let text = unsafe { input_text(symbol, len, "symbol")? };
    let n = catalog::find(text).map_err(Fail::Core)?;
    // SAFETY: the caller gives a writable output struct.
    unsafe { emit_number(n, out) }
}
/// A measured input of `double`: nominal value and standard deviation.
#[repr(C)] // C layout; the optional header is written by hand
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmMeasured {
    /// The nominal value.
    pub value: f64,
    /// The standard deviation, finite and not negative.
    pub std_dev: f64,
}

/// A measured output of `double`: value, standard deviation and note (last).
#[repr(C)] // C layout; the optional header is written by hand
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmMeasuredOut {
    /// The plain result.
    pub value: f64,
    /// The standard deviation of the result.
    pub std_dev: f64,
    /// 0, or `kind + 256 * (input + 1)`.
    pub note: i32,
}

/// A measured input of `float`.
#[repr(C)] // C layout; the optional header is written by hand
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmMeasuredF32 {
    /// The nominal value.
    pub value: f32,
    /// The standard deviation, finite and not negative.
    pub std_dev: f32,
}

/// A measured output of `float`.
#[repr(C)] // C layout; the optional header is written by hand
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// The plain result.
    pub value: f32,
    /// The standard deviation of the result.
    pub std_dev: f32,
    /// 0, or `kind + 256 * (input + 1)`.
    pub note: i32,
}

/// The failure of the measured input `name` (its constructor failed); `inputs` are the C names.
fn measured_fail(e: &UncertainError, name: &str, inputs: &[&str]) -> Fail {
    let position = inputs.iter().position(|n| *n == name);
    match e {
        UncertainError::BadStdDev { .. } => Fail::Ready(Fault {
            code: at(RM_DIMENSIONAL_BAD_STD_DEV, position),
            field: "std_dev",
            reason: "a standard deviation is negative, infinite or NaN",
        }),
        other => Fail::Ready(uncertain_fault(other, inputs)),
    }
}

/// The note of a warning that names `input`.
fn measured_note(
    warning: Option<ricemath_dimensional::uncertain::Warning>,
    inputs: &[&str],
) -> i32 {
    warning.map_or(0, |w| {
        let place = inputs.iter().position(|n| *n == w.input).unwrap_or(0);
        RM_DIMENSIONAL_NOTE_NEAR_LIMIT + 256 * i32::try_from(place + 1).unwrap_or(0)
    })
}

/// One exported measured function of the float type `$t`.
macro_rules! measured_one {
    ($doc:literal, $name:ident, $min:ident, $mout:ident, $core:path, ($($arg:ident),+)) => {
        #[doc = $doc]
        ///
        /// Each input is a measured struct in plain order. A zero note means no report. The
        /// output changes only on code 0.
        ///
        /// # Safety
        ///
        /// `out` is null, or is aligned and valid for a write of one struct. `detail` is null, or
        /// is aligned and valid for a write of one struct. They overlap no other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $min,)+ out: *mut $mout, detail: *mut RmDimensionalErrorDetail) -> i32 {
            let inputs: &[&str] = &[$(stringify!($arg)),+, "out"];
            if out.is_null() {
                let fault = Fault {
                    code: at(RM_DIMENSIONAL_NULL_POINTER, Some(inputs.len() - 1)),
                    field: "out",
                    reason: "the pointer is null",
                };
                return finish(Err(fault), detail);
            }
            let result = run(inputs, || {
                $(
                    let $arg = ricemath_dimensional::uncertain::Measured::new($arg.value, $arg.std_dev)
                        .map_err(|e| measured_fail(&UncertainError::from(e), stringify!($arg), inputs))?;
                )+
                let u = $core($($arg),+).map_err(|e| Fail::Ready(uncertain_fault(&e, inputs)))?;
                let note = measured_note(u.warning, inputs);
                // SAFETY: `out` is not null and the caller keeps the rules of `# Safety`.
                unsafe { out.write($mout { value: u.value, std_dev: u.std_dev, note }) };
                Ok(())
            });
            finish(result, detail)
        }
    };
}

/// The `double` and the `float` measured function of one core function.
macro_rules! measured_export {
    ($doc:literal, $name:ident, $name_f32:ident, $core:path, $args:tt) => {
        measured_one!($doc, $name, RmMeasured, RmMeasuredOut, $core, $args);
        measured_one!(
            $doc,
            $name_f32,
            RmMeasuredF32,
            RmMeasuredOutF32,
            $core,
            $args
        );
    };
}

measured_export!(
    "Measured form of `reynolds`.",
    rm_dimensional_reynolds_u,
    rm_dimensional_reynolds_f32_u,
    flow::reynolds_u,
    (rho, v, l, mu)
);
measured_export!(
    "Measured form of `reynolds_kinematic`.",
    rm_dimensional_reynolds_kinematic_u,
    rm_dimensional_reynolds_kinematic_f32_u,
    flow::reynolds_kinematic_u,
    (v, l, nu)
);
measured_export!(
    "Measured form of `mach`.",
    rm_dimensional_mach_u,
    rm_dimensional_mach_f32_u,
    flow::mach_u,
    (v, c)
);
measured_export!(
    "Measured form of `froude`.",
    rm_dimensional_froude_u,
    rm_dimensional_froude_f32_u,
    flow::froude_u,
    (v, g, l)
);
measured_export!(
    "Measured form of `euler`.",
    rm_dimensional_euler_u,
    rm_dimensional_euler_f32_u,
    flow::euler_u,
    (dp, rho, v)
);
measured_export!(
    "Measured form of `strouhal`.",
    rm_dimensional_strouhal_u,
    rm_dimensional_strouhal_f32_u,
    forces::strouhal_u,
    (f, l, v)
);
measured_export!(
    "Measured form of `knudsen`.",
    rm_dimensional_knudsen_u,
    rm_dimensional_knudsen_f32_u,
    forces::knudsen_u,
    (lambda, l)
);
measured_export!(
    "Measured form of `weber`.",
    rm_dimensional_weber_u,
    rm_dimensional_weber_f32_u,
    forces::weber_u,
    (rho, v, l, sigma)
);
measured_export!(
    "Measured form of `capillary`.",
    rm_dimensional_capillary_u,
    rm_dimensional_capillary_f32_u,
    forces::capillary_u,
    (mu, v, sigma)
);
measured_export!(
    "Measured form of `bond`.",
    rm_dimensional_bond_u,
    rm_dimensional_bond_f32_u,
    forces::bond_u,
    (drho, g, l, sigma)
);
measured_export!(
    "Measured form of `prandtl`.",
    rm_dimensional_prandtl_u,
    rm_dimensional_prandtl_f32_u,
    heat::prandtl_u,
    (cp, mu, k)
);
measured_export!(
    "Measured form of `nusselt`.",
    rm_dimensional_nusselt_u,
    rm_dimensional_nusselt_f32_u,
    heat::nusselt_u,
    (h, l, k)
);
measured_export!(
    "Measured form of `biot`.",
    rm_dimensional_biot_u,
    rm_dimensional_biot_f32_u,
    heat::biot_u,
    (h, l, k)
);
measured_export!(
    "Measured form of `peclet`.",
    rm_dimensional_peclet_u,
    rm_dimensional_peclet_f32_u,
    heat::peclet_u,
    (v, l, alpha)
);
measured_export!(
    "Measured form of `stanton`.",
    rm_dimensional_stanton_u,
    rm_dimensional_stanton_f32_u,
    heat::stanton_u,
    (h, rho, v, cp)
);
measured_export!(
    "Measured form of `fourier`.",
    rm_dimensional_fourier_u,
    rm_dimensional_fourier_f32_u,
    heat::fourier_u,
    (alpha, t, l)
);
measured_export!(
    "Measured form of `schmidt`.",
    rm_dimensional_schmidt_u,
    rm_dimensional_schmidt_f32_u,
    mass::schmidt_u,
    (nu, d)
);
measured_export!(
    "Measured form of `sherwood`.",
    rm_dimensional_sherwood_u,
    rm_dimensional_sherwood_f32_u,
    mass::sherwood_u,
    (hm, l, d)
);
measured_export!(
    "Measured form of `lewis`.",
    rm_dimensional_lewis_u,
    rm_dimensional_lewis_f32_u,
    mass::lewis_u,
    (alpha, d)
);
measured_export!(
    "Measured form of `mass_peclet`.",
    rm_dimensional_mass_peclet_u,
    rm_dimensional_mass_peclet_f32_u,
    mass::mass_peclet_u,
    (v, l, d)
);
measured_export!(
    "Measured form of `grashof`.",
    rm_dimensional_grashof_u,
    rm_dimensional_grashof_f32_u,
    convection::grashof_u,
    (g, beta, dt, l, nu)
);
measured_export!(
    "Measured form of `rayleigh`.",
    rm_dimensional_rayleigh_u,
    rm_dimensional_rayleigh_f32_u,
    convection::rayleigh_u,
    (g, beta, dt, l, nu, alpha)
);
measured_export!(
    "Measured form of `richardson`.",
    rm_dimensional_richardson_u,
    rm_dimensional_richardson_f32_u,
    convection::richardson_u,
    (g, beta, dt, l, v)
);
measured_export!(
    "Measured form of `eckert`.",
    rm_dimensional_eckert_u,
    rm_dimensional_eckert_f32_u,
    convection::eckert_u,
    (v, cp, dt)
);
measured_export!(
    "Measured form of `archimedes`.",
    rm_dimensional_archimedes_u,
    rm_dimensional_archimedes_f32_u,
    forces::archimedes_u,
    (rho, drho, g, l, mu)
);
measured_export!(
    "Measured form of `galilei`.",
    rm_dimensional_galilei_u,
    rm_dimensional_galilei_f32_u,
    forces::galilei_u,
    (g, l, nu)
);
measured_export!(
    "Measured form of `morton`.",
    rm_dimensional_morton_u,
    rm_dimensional_morton_f32_u,
    forces::morton_u,
    (g, mu, drho, rho, sigma)
);
measured_export!(
    "Measured form of `ohnesorge`.",
    rm_dimensional_ohnesorge_u,
    rm_dimensional_ohnesorge_f32_u,
    forces::ohnesorge_u,
    (mu, rho, sigma, l)
);
measured_export!(
    "Measured form of `dean`.",
    rm_dimensional_dean_u,
    rm_dimensional_dean_f32_u,
    forces::dean_u,
    (rho, v, d, mu, dc)
);
measured_export!(
    "Measured form of `rossby`.",
    rm_dimensional_rossby_u,
    rm_dimensional_rossby_f32_u,
    forces::rossby_u,
    (v, f, l)
);
measured_export!(
    "Measured form of `ekman`.",
    rm_dimensional_ekman_u,
    rm_dimensional_ekman_f32_u,
    forces::ekman_u,
    (nu, f, l)
);
measured_export!(
    "Measured form of `cauchy`.",
    rm_dimensional_cauchy_u,
    rm_dimensional_cauchy_f32_u,
    forces::cauchy_u,
    (rho, v, k_bulk)
);
measured_export!(
    "Measured form of `stokes_number`.",
    rm_dimensional_stokes_number_u,
    rm_dimensional_stokes_number_f32_u,
    forces::stokes_number_u,
    (tau, v, l)
);
measured_export!(
    "Measured form of `hartmann`.",
    rm_dimensional_hartmann_u,
    rm_dimensional_hartmann_f32_u,
    forces::hartmann_u,
    (b, l, sigma_e, mu)
);
measured_export!(
    "Measured form of `jakob`.",
    rm_dimensional_jakob_u,
    rm_dimensional_jakob_f32_u,
    heat::jakob_u,
    (cp, dt, h_fg)
);
measured_export!(
    "Measured form of `stefan`.",
    rm_dimensional_stefan_u,
    rm_dimensional_stefan_f32_u,
    heat::stefan_u,
    (cp, dt, l_f)
);
measured_export!(
    "Measured form of `graetz`.",
    rm_dimensional_graetz_u,
    rm_dimensional_graetz_f32_u,
    heat::graetz_u,
    (v, d, x, alpha)
);
measured_export!(
    "Measured form of `boiling`.",
    rm_dimensional_boiling_u,
    rm_dimensional_boiling_f32_u,
    heat::boiling_u,
    (q, mass_flux, h_fg)
);
measured_export!(
    "Measured form of `damkohler`.",
    rm_dimensional_damkohler_u,
    rm_dimensional_damkohler_f32_u,
    mass::damkohler_u,
    (k, l, v)
);
measured_export!(
    "Measured form of `thiele_modulus`.",
    rm_dimensional_thiele_modulus_u,
    rm_dimensional_thiele_modulus_f32_u,
    mass::thiele_modulus_u,
    (l, k, d)
);
measured_export!(
    "Measured form of `mass_stanton`.",
    rm_dimensional_mass_stanton_u,
    rm_dimensional_mass_stanton_f32_u,
    mass::mass_stanton_u,
    (hm, v)
);
measured_export!(
    "Measured form of `mass_biot`.",
    rm_dimensional_mass_biot_u,
    rm_dimensional_mass_biot_f32_u,
    mass::mass_biot_u,
    (hm, l, d)
);

macro_rules! export_exact {
    ($doc:literal, $name:ident, $adapter:ident, $args:tt) => {
        export_one!($doc, $name, f64, $adapter, $args);
    };
}
export_exact!("The dimension of a product.", rm_dimensional_dimension_product, dimension_product, (a: in_dimension, b: in_dimension, out: out_dimension));
export_exact!("The dimension of a quotient.", rm_dimensional_dimension_quotient, dimension_quotient, (a: in_dimension, b: in_dimension, out: out_dimension));
export_exact!("An integer power of a dimension.", rm_dimensional_dimension_power, dimension_power, (a: in_dimension, k: int32, out: out_dimension));
export_exact!("A reduced exact fraction.", rm_dimensional_rational_new, rational_new, (num: int64, den: int64, out: out_rational));
export_exact!("The sum of two fractions.", rm_dimensional_rational_checked_add, rational_add, (a: in_rational, b: in_rational, out: out_rational));
export_exact!("The difference of two fractions.", rm_dimensional_rational_checked_sub, rational_sub, (a: in_rational, b: in_rational, out: out_rational));
export_exact!("The product of two fractions.", rm_dimensional_rational_checked_mul, rational_mul, (a: in_rational, b: in_rational, out: out_rational));
export_exact!("The quotient of two fractions.", rm_dimensional_rational_checked_div, rational_div, (a: in_rational, b: in_rational, out: out_rational));
export_exact!("The negative of a fraction.", rm_dimensional_rational_checked_neg, rational_neg, (a: in_rational, out: out_rational));
export_exact!("A dimension as text ending with 0.", rm_dimensional_format_dimension, format_dimension, (d: in_dimension, buf: out_text, buf_len: size, text_len: out_size));
export_exact!("Parses dimension text of a given byte length.", rm_dimensional_parse_dimension, parse_dimension, (text: in_text, text_len: size, out: out_dimension));
export_exact!("Finds a named number by its symbol bytes.", rm_dimensional_find, find, (symbol: in_text, symbol_len: size, out: out_number));
export_exact!("A named number at a catalog index.", rm_dimensional_catalog, catalog_entry, (index: size, out: out_number));

float_adapter!(archimedes, forces::archimedes, (rho, drho, g, l, mu));
float_adapter!(galilei, forces::galilei, (g, l, nu));
float_adapter!(morton, forces::morton, (g, mu, drho, rho, sigma));
float_adapter!(ohnesorge, forces::ohnesorge, (mu, rho, sigma, l));
float_adapter!(dean, forces::dean, (rho, v, d, mu, dc));
float_adapter!(rossby, forces::rossby, (v, f, l));
float_adapter!(ekman, forces::ekman, (nu, f, l));
float_adapter!(cauchy, forces::cauchy, (rho, v, k_bulk));
float_adapter!(stokes_number, forces::stokes_number, (tau, v, l));
float_adapter!(hartmann, forces::hartmann, (b, l, sigma_e, mu));
export!("The archimedes number.", rm_dimensional_archimedes, rm_dimensional_archimedes_f32, archimedes, (rho: value, drho: value, g: value, l: value, mu: value, out: out));
export!("The galilei number.", rm_dimensional_galilei, rm_dimensional_galilei_f32, galilei, (g: value, l: value, nu: value, out: out));
export!("The morton number.", rm_dimensional_morton, rm_dimensional_morton_f32, morton, (g: value, mu: value, drho: value, rho: value, sigma: value, out: out));
export!("The ohnesorge number.", rm_dimensional_ohnesorge, rm_dimensional_ohnesorge_f32, ohnesorge, (mu: value, rho: value, sigma: value, l: value, out: out));
export!("The dean number.", rm_dimensional_dean, rm_dimensional_dean_f32, dean, (rho: value, v: value, d: value, mu: value, dc: value, out: out));
export!("The rossby number.", rm_dimensional_rossby, rm_dimensional_rossby_f32, rossby, (v: value, f: value, l: value, out: out));
export!("The ekman number.", rm_dimensional_ekman, rm_dimensional_ekman_f32, ekman, (nu: value, f: value, l: value, out: out));
export!("The cauchy number.", rm_dimensional_cauchy, rm_dimensional_cauchy_f32, cauchy, (rho: value, v: value, k_bulk: value, out: out));
export!("The stokes number number.", rm_dimensional_stokes_number, rm_dimensional_stokes_number_f32, stokes_number, (tau: value, v: value, l: value, out: out));
export!("The hartmann number.", rm_dimensional_hartmann, rm_dimensional_hartmann_f32, hartmann, (b: value, l: value, sigma_e: value, mu: value, out: out));
float_adapter!(jakob, heat::jakob, (cp, dt, h_fg));
float_adapter!(stefan, heat::stefan, (cp, dt, l_f));
float_adapter!(graetz, heat::graetz, (v, d, x, alpha));
float_adapter!(boiling, heat::boiling, (q, mass_flux, h_fg));
float_adapter!(damkohler, mass::damkohler, (k, l, v));
float_adapter!(thiele_modulus, mass::thiele_modulus, (l, k, d));
float_adapter!(mass_stanton, mass::mass_stanton, (hm, v));
float_adapter!(mass_biot, mass::mass_biot, (hm, l, d));
export!("The Jakob number `cp dt / h_fg`.", rm_dimensional_jakob, rm_dimensional_jakob_f32, jakob, (cp: value, dt: value, h_fg: value, out: out));
export!("The Stefan number `cp dt / l_f`.", rm_dimensional_stefan, rm_dimensional_stefan_f32, stefan, (cp: value, dt: value, l_f: value, out: out));
export!("The Graetz number `v d^2 / (x alpha)`.", rm_dimensional_graetz, rm_dimensional_graetz_f32, graetz, (v: value, d: value, x: value, alpha: value, out: out));
export!("The boiling number `q / (mass_flux h_fg)`.", rm_dimensional_boiling, rm_dimensional_boiling_f32, boiling, (q: value, mass_flux: value, h_fg: value, out: out));
export!("The Damkohler number `k l / v`.", rm_dimensional_damkohler, rm_dimensional_damkohler_f32, damkohler, (k: value, l: value, v: value, out: out));
export!("The Thiele modulus `sqrt(l^2 k / d)`.", rm_dimensional_thiele_modulus, rm_dimensional_thiele_modulus_f32, thiele_modulus, (l: value, k: value, d: value, out: out));
export!("The mass Stanton number `hm / v`.", rm_dimensional_mass_stanton, rm_dimensional_mass_stanton_f32, mass_stanton, (hm: value, v: value, out: out));
export!("The mass Biot number `hm l / d`.", rm_dimensional_mass_biot, rm_dimensional_mass_biot_f32, mass_biot, (hm: value, l: value, d: value, out: out));
/// The number of catalog entries.
#[rustfmt::skip]
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_catalog_len() -> usize { catalog().len() }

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
    let mut src = text;
    let mut dst: &mut [u8] = &mut out;
    while let (Some((s, s_rest)), Some((d, d_rest))) = (src.split_first(), dst.split_first_mut()) {
        *d = *s;
        src = s_rest;
        dst = d_rest;
    }
    out
};

unsafe fn repeating_by_preference(
    v: Vars,
    n: usize,
    order: *const usize,
    len: usize,
    out: *mut usize,
    cap: usize,
    count: *mut usize,
) -> R {
    // SAFETY: the export checked nulls; the caller provides `len` readable indices.
    let order = unsafe { core::slice::from_raw_parts(order, len) };
    let mut indices = [0; RM_DIMENSIONAL_BASE_COUNT];
    let target = indices
        .get_mut(..cap.min(RM_DIMENSIONAL_BASE_COUNT))
        .unwrap_or_default();
    // SAFETY: the caller provides readable variables.
    let used = unsafe { with_vars(v, n, |v| pi::repeating_by_preference(v, order, target))? };
    // SAFETY: the core checked capacity; output pointers are valid.
    unsafe { emit(out, &indices, used, count) };
    Ok(())
}

unsafe fn is_repeating_set(v: Vars, n: usize, r: *const usize, rn: usize, o: *mut usize) -> R {
    // SAFETY: the caller provides `rn` readable indices.
    let repeating = unsafe { core::slice::from_raw_parts(r, rn) };
    // SAFETY: the caller provides readable variables.
    let valid = unsafe { with_vars(v, n, |v| pi::is_repeating_set(v, repeating))? };
    // SAFETY: the output pointer is valid.
    unsafe { put(o, usize::from(valid)) };
    Ok(())
}

unsafe fn read_group(group: *const Rv, len: usize) -> Result<[Fraction; 17], Fail> {
    let mut result = [Fraction::ZERO; 17];
    for (i, slot) in result.iter_mut().take(len).enumerate() {
        // SAFETY: the caller provides `len` readable fractions.
        *slot = rational(unsafe { &*group.wrapping_add(i) }).map_err(|e| Fail::In(e, "group"))?;
    }
    Ok(result)
}

// Both evaluators convert the same rational group and length-tagged float vectors.
macro_rules! group_value {
    ($name:ident, ($($vector:ident: $len:ident),+), ($($extra:ident),*)) => {
        unsafe fn $name<T: Float>(
            g: *const Rv, n: usize, $($vector: *const T, $len: usize,)*
            $($extra: usize,)* out: *mut T,
        ) -> R {
            // SAFETY: the caller provides readable group fractions.
            let group = unsafe { read_group(g, n)? };
            // SAFETY: the caller provides each vector's declared number of entries.
            $(let $vector = unsafe { core::slice::from_raw_parts($vector, $len) };)*
            let value = pi::$name(
                group.get(..n.min(17)).unwrap_or_default(), $($vector,)* $($extra,)*
            ).map_err(Fail::Core)?;
            // SAFETY: the export checked the output pointer; the caller provides storage.
            unsafe { put(out, value) };
            Ok(())
        }
    };
}
group_value!(pi_value, (values: count), ());
group_value!(prototype_value, (model: model_len, prototype: prototype_len), (unknown));

export_one!("Repeating indices in preference order.", rm_dimensional_repeating_by_preference, f64, repeating_by_preference, (vars: in_dimension, vars_len: size, order: in_size, order_len: size, out: out_size, out_len: size, out_count: out_size));
export_one!("Whether repeating variables form a spanning independent set; out is 0 or 1.", rm_dimensional_is_repeating_set, f64, is_repeating_set, (vars: in_dimension, vars_len: size, repeating: in_size, repeating_len: size, out: out_size));
export!("Evaluate a rational pi group.", rm_dimensional_pi_value, rm_dimensional_pi_value_f32, pi_value, (group: in_rational, group_len: size, values: in_values, values_len: size, out: out));
export!("Solve a prototype value preserving a pi group.", rm_dimensional_prototype_value, rm_dimensional_prototype_value_f32, prototype_value, (group: in_rational, group_len: size, model: in_values, model_len: size, prototype: in_values, prototype_len: size, unknown: size, out: out));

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
    fn rows() -> [Row; 32] {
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
            row!(rm_dimensional_jakob, rm_dimensional_jakob_f32, heat::jakob, (0, 1, 2), [4181.3, -12.3, 2.3e6], [4.0, 2.0, 8.0], 1.0),
            row!(rm_dimensional_stefan, rm_dimensional_stefan_f32, heat::stefan, (0, 1, 2), [2100.3, 12.3, 3.3e5], [4.0, 2.0, 8.0], 1.0),
            row!(rm_dimensional_graetz, rm_dimensional_graetz_f32, heat::graetz, (0, 1, 2, 3), [1.3, 0.03, 2.5, 1.4e-7], [8.0, 2.0, 4.0, 2.0], 4.0),
            row!(rm_dimensional_boiling, rm_dimensional_boiling_f32, heat::boiling, (0, 1, 2), [1.5e5, 300.3, 2.3e6], [8.0, 2.0, 4.0], 1.0),
            row!(rm_dimensional_damkohler, rm_dimensional_damkohler_f32, mass::damkohler, (0, 1, 2), [0.3, 0.7, 1.9], [8.0, 2.0, 4.0], 4.0),
            row!(rm_dimensional_thiele_modulus, rm_dimensional_thiele_modulus_f32, mass::thiele_modulus, (0, 1, 2), [0.01, 0.3, 2.1e-9], [2.0, 8.0, 2.0], 4.0),
            row!(rm_dimensional_mass_stanton, rm_dimensional_mass_stanton_f32, mass::mass_stanton, (0, 1), [0.013, 1.7], [8.0, 4.0], 2.0),
            row!(rm_dimensional_mass_biot, rm_dimensional_mass_biot_f32, mass::mass_biot, (0, 1, 2), [0.013, 0.7, 2.1e-5], [8.0, 2.0, 4.0], 4.0),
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

    type D = RmDimensionalErrorDetail;

    /// `rm_dimensional_reynolds` with `[rho, v, l, mu]`.
    fn rey(a: [f64; 4], out: *mut f64, d: *mut D) -> i32 {
        // SAFETY: the tests give null or pointers to live locals.
        // SAFETY: the tests give null or pointers to live locals and exact lengths.
        unsafe { rm_dimensional_reynolds(a[0], a[1], a[2], a[3], out, d) }
    }

    /// `rm_dimensional_eckert` with `[v, cp, dt]`.
    fn eck(a: [f64; 3], out: *mut f64, d: *mut D) -> i32 {
        // SAFETY: the tests give null or pointers to live locals.
        // SAFETY: the tests give null or pointers to live locals and exact lengths.
        unsafe { rm_dimensional_eckert(a[0], a[1], a[2], out, d) }
    }

    /// `rm_dimensional_eckert_f32` with `[v, cp, dt]`.
    fn eck32(a: [f32; 3], out: *mut f32, d: *mut D) -> i32 {
        // SAFETY: the tests give null or pointers to live locals.
        // SAFETY: the tests give null or pointers to live locals and exact lengths.
        unsafe { rm_dimensional_eckert_f32(a[0], a[1], a[2], out, d) }
    }

    /// Checks code, field, reason and the unused numbers of `d`.
    fn check(d: &D, code: i32, field: &str, reason: &str) {
        assert_eq!((d.code, d.set), (code, 0));
        assert_eq!(
            (text(&d.field).as_str(), text(&d.reason).as_str()),
            (field, reason)
        );
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
    }

    #[test]
    fn details_of_error_calls() {
        let null = core::ptr::null_mut();
        let mut out = f64::from(UNSET);
        let mut out32 = UNSET;
        let mut d = dirty();
        assert_eq!(rey([1.0, 1.0, 1.0, 0.0], &raw mut out, &raw mut d), 1025);
        check(&d, 1025, "mu", "must be finite and greater than 0");
        assert_eq!(rey([1.0, 1.0, 1.0, 0.0], &raw mut out, null), 1025);

        let mut d = dirty();
        assert_eq!(eck32([1.0, 1.0, 0.0], &raw mut out32, &raw mut d), 769);
        check(&d, 769, "dt", "must not be 0");
        let mut d = dirty();
        assert_eq!(eck([1.0, 1.0, 0.0], &raw mut out, &raw mut d), 769);
        check(&d, 769, "dt", "must not be 0");
        assert_eq!(eck([1.0, 1.0, 0.0], &raw mut out, null), 769);

        let big = [f64::MAX, f64::MAX, 1.0, 1.0];
        let mut d = dirty();
        assert_eq!(rey(big, &raw mut out, &raw mut d), 2);
        check(&d, 2, "", "the result is not a finite value of the type");
        assert_eq!(rey(big, &raw mut out, null), 2);

        for mu in [1.0, 0.0] {
            let mut d = dirty();
            let no_out = core::ptr::null_mut();
            assert_eq!(rey([1.0, 1.0, 1.0, mu], no_out, &raw mut d), 1283);
            check(&d, 1283, "out", "the pointer is null");
            assert_eq!(rey([1.0, 1.0, 1.0, mu], no_out, null), 1283);
        }
        assert_eq!(out.to_bits(), f64::from(UNSET).to_bits());
        assert_eq!(out32.to_bits(), UNSET.to_bits());
    }

    #[test]
    fn success_clears_the_detail() {
        let mut out = 0.0_f64;
        let mut d = dirty();
        assert_eq!(rey([1.0; 4], &raw mut out, &raw mut d), 0);
        assert_eq!(d, D::ZERO);
        let mut out32 = 0.0_f32;
        let mut d = dirty();
        assert_eq!(eck32([1.0; 3], &raw mut out32, &raw mut d), 0);
        assert_eq!(d, D::ZERO);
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

    /// One failed call of the kind `i`; gives its detail.
    fn failed(i: usize) -> D {
        let mut d = dirty();
        let mut out = 0.0_f64;
        let no_out = core::ptr::null_mut();
        let code = match i {
            0 => rey([1.0, 1.0, 1.0, 0.0], &raw mut out, &raw mut d),
            1 => eck([1.0, 1.0, 0.0], &raw mut out, &raw mut d),
            2 => rey([1.0; 4], no_out, &raw mut d),
            _ => rey([f64::MAX, f64::MAX, 1.0, 1.0], &raw mut out, &raw mut d),
        };
        assert_eq!(code, d.code);
        d
    }

    #[test]
    fn threads_keep_their_own_details() {
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..4)
                .map(|i| s.spawn(move || (0..200).map(|_| failed(i)).next_back().unwrap()))
                .collect();
            let got: Vec<_> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
            let want = [(1025, "mu"), (769, "dt"), (1283, "out"), (2, "")];
            for (g, w) in got.iter().zip(want) {
                assert_eq!((g.code, text(&g.field).as_str()), w);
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

    use super::{
        rm_dimensional_default_repeating as f_rep, rm_dimensional_echelon_form as f_ech,
        rm_dimensional_nullspace_basis as f_null, rm_dimensional_pi_groups as f_pi,
        rm_dimensional_product_dimension as f_prod, rm_dimensional_rank as f_rank,
    };
    use ricemath_dimensional::Dimension as Dim;

    type Dv = RmDimensionalDimension;
    type Rv = RmDimensionalRational;
    type IRow = [i64; 16];
    type RRow = [Rv; 16];
    const MARK: i64 = 12345;
    const ND: *mut D = core::ptr::null_mut();
    macro_rules! c {
        ($f:ident($($a:expr),*)) => {
            // SAFETY: the tests give null or pointers to live locals and exact lengths.
            unsafe { $f($($a),*) }
        };
    }
    const NU: *mut usize = core::ptr::null_mut();

    fn cv(v: &[Dim]) -> Vec<Dv> {
        v.iter().map(dimension_of).collect()
    }
    fn rat(n: i64, d: i64) -> Rv {
        Rv { num: n, den: d }
    }
    fn ech(x: i64) -> RmDimensionalEchelon {
        let mut e = echelon_of(&Echelon::new(&[Dim::LENGTH]).unwrap());
        e.entries = [[rat(x, 1); 16]; 7];
        e
    }
    fn sets() -> [Vec<Dim>; 4] {
        let (l, t, s) = (Dim::LENGTH, Dim::TIME, Dim::SPEED);
        [
            vec![Dim::FORCE, l, s, Dim::DENSITY, Dim::DYNAMIC_VISCOSITY],
            vec![t, l, Dim::MASS, Dim::ACCELERATION],
            vec![Dim::AREA, l, t],
            vec![Dim::DENSITY, s, l, Dim::DYNAMIC_VISCOSITY],
        ]
    }

    fn c_rank(v: &[Dv], o: &mut usize, d: *mut D) -> i32 {
        // SAFETY: the tests give pointers to live locals and exact lengths.
        unsafe { f_rank(v.as_ptr(), v.len(), o, d) }
    }
    fn c_prod(v: &[Dv], e: &[i64], o: &mut Dv) -> i32 {
        // SAFETY: the tests give pointers to live locals and exact lengths.
        unsafe { f_prod(v.as_ptr(), v.len(), e.as_ptr(), e.len(), o, ND) }
    }
    fn c_null(v: &[Dv], o: &mut [IRow], n: &mut usize) -> i32 {
        // SAFETY: the tests give pointers to live locals and exact lengths.
        unsafe { f_null(v.as_ptr(), v.len(), o.as_mut_ptr(), o.len(), n, ND) }
    }
    fn c_rep(v: &[Dv], o: &mut [usize], n: &mut usize) -> i32 {
        // SAFETY: the tests give pointers to live locals and exact lengths.
        unsafe { f_rep(v.as_ptr(), v.len(), o.as_mut_ptr(), o.len(), n, ND) }
    }
    fn c_pi(v: &[Dv], r: &[usize], o: &mut [RRow], n: &mut usize, d: *mut D) -> i32 {
        let (vp, rp, op) = (v.as_ptr(), r.as_ptr(), o.as_mut_ptr());
        // SAFETY: the tests give pointers to live locals and exact lengths.
        unsafe { f_pi(vp, v.len(), rp, r.len(), op, o.len(), n, d) }
    }

    #[test]
    fn exact_functions_equal_the_core() {
        for set in sets().into_iter().take(3) {
            let c = cv(&set);
            let mut e = ech(MARK);
            // SAFETY: pointers to live locals and exact lengths.
            assert_eq!(unsafe { f_ech(c.as_ptr(), c.len(), &raw mut e, ND) }, 0);
            assert_eq!(e, echelon_of(&Echelon::new(&set).unwrap()));
            let (mut r, mut count) = (0, 0);
            assert_eq!(c_rank(&c, &mut r, ND), 0);
            assert_eq!(r, matrix::rank(&set).unwrap());
            let (mut rows, mut want) = ([[MARK; 16]; 16], [[0; 16]; 16]);
            assert_eq!(c_null(&c, &mut rows, &mut count), 0);
            let k = nullspace::nullspace_basis(&set, &mut want).unwrap();
            assert_eq!((count, rows[..k] == want[..k]), (k, true));
            assert!(rows[k..].iter().all(|x| *x == [MARK; 16]));
            let (mut idx, mut want_idx) = ([99; 7], [0; 7]);
            assert_eq!(c_rep(&c, &mut idx, &mut count), 0);
            let k = pi::default_repeating(&set, &mut want_idx).unwrap();
            assert_eq!((count, idx[..k] == want_idx[..k]), (k, true));
            let (mut g, mut want_g) = ([[rat(MARK, 1); 16]; 16], [[Fraction::ZERO; 16]; 16]);
            let n = pi::pi_groups(&set, &want_idx[..k], &mut want_g).unwrap();
            assert_eq!(c_pi(&c, &idx[..k], &mut g, &mut count, ND), 0);
            assert_eq!(count, n);
            for (row, w) in g.iter().zip(&want_g).take(n) {
                assert!(row.iter().zip(w).all(|(a, b)| *a == rational_of(b)));
            }
            assert!(g[n..].iter().all(|x| *x == [rat(MARK, 1); 16]));
        }
    }

    #[test]
    fn exact_values() {
        let [d, p, a, r] = sets().map(|s| cv(&s));
        let mut n = 0;
        assert_eq!(c_rank(&d, &mut n, ND), 0);
        assert_eq!(n, 3);
        let mut out = Dv { exponents: [9; 7] };
        assert_eq!(c_prod(&r, &[1, 1, 1, -1], &mut out), 0);
        assert_eq!(out.exponents, [0; 7]);
        let mut rows = [[MARK; 16]; 4];
        assert_eq!(c_null(&p, &mut rows, &mut n), 0);
        assert_eq!((n, rows[0][..4].to_vec()), (1, vec![2, -1, 0, 1]));
        assert_eq!(rows[0][4..], [0; 12]);
        assert!(rows[1..].iter().all(|x| *x == [MARK; 16]));
        let mut idx = [99; 3];
        assert_eq!(c_rep(&a, &mut idx, &mut n), 0);
        assert_eq!((n, idx), (2, [0, 2, 99]));
        let mut g = [[rat(MARK, 1); 16]; 2];
        assert_eq!(c_pi(&a, &[0, 2], &mut g, &mut n, ND), 0);
        let want = [rat(-1, 2), rat(1, 1), rat(0, 1), rat(0, 1)];
        assert_eq!((n, g[0][..4].to_vec()), (1, want.to_vec()));
        let one = cv(&[Dim::DIMENSIONLESS]);
        assert_eq!(c_pi(&one, &[], &mut g, &mut n, ND), 0);
        assert_eq!((n, g[0][0]), (1, rat(1, 1)));
    }

    /// Every function with the variables `v` of length `n`; the codes in order.
    fn all_codes(v: *const Dv, n: usize) -> [i32; 6] {
        let (mut e, mut u, mut o) = (ech(0), 0, Dv { exponents: [0; 7] });
        let (mut ir, mut rr, mut ix) = ([[0; 16]; 16], [[rat(0, 1); 16]; 16], [0; 7]);
        [
            c!(f_ech(v, n, &raw mut e, ND)),
            c!(f_rank(v, n, &raw mut u, ND)),
            c!(f_prod(v, n, [0; 17].as_ptr(), 1, &raw mut o, ND)),
            c!(f_null(v, n, ir.as_mut_ptr(), 16, &raw mut u, ND)),
            c!(f_rep(v, n, ix.as_mut_ptr(), 7, &raw mut u, ND)),
            c!(f_pi(
                v,
                n,
                [0].as_ptr(),
                1,
                rr.as_mut_ptr(),
                16,
                &raw mut u,
                ND
            )),
        ]
    }

    #[test]
    fn bad_variables_and_codes() {
        let (big, one) = (cv(&[Dim::LENGTH; 17]), cv(&[Dim::LENGTH]));
        let bad = cv(&[Dim { exponents: [17; 7] }]);
        let calls = [(one.as_ptr(), 0), (big.as_ptr(), 17), (bad.as_ptr(), 1)];
        assert!(calls.iter().all(|(v, n)| all_codes(*v, *n) == [257; 6]));
        assert_eq!(all_codes(core::ptr::null(), 1), [259; 6]);
        assert_eq!(all_codes(core::ptr::null(), 0), [259; 6]);
        // (e) a huge length reads 17 entries only.
        assert_eq!(all_codes(big.as_ptr(), usize::MAX), [257; 6]);
    }

    #[test]
    fn codes_of_each_function() {
        let [d, _, a, r] = sets().map(|s| cv(&s));
        let (mut out, mut n) = (Dv { exponents: [9; 7] }, 7);
        assert_eq!(c_prod(&r, &[1, 1, 1], &mut out), 769);
        assert_eq!(c_prod(&r, &[i64::MAX, 1, 1, -1], &mut out), 2);
        assert_eq!(out.exponents, [9; 7]);
        let (mut rows, mut idx, mut g) = ([[MARK; 16]], [99], [[rat(MARK, 1); 16]]);
        assert_eq!(c_null(&d, &mut rows, &mut n), 769);
        assert_eq!(c_rep(&a, &mut idx, &mut n), 769);
        for rep in [&[0, 3][..], &[0, 0], &[0], &[0, 1]] {
            assert_eq!(c_pi(&a, rep, &mut g, &mut n, ND), 769);
        }
        assert_eq!(c_pi(&a, &[0, 2], &mut [], &mut n, ND), 1281);
        assert_eq!(
            (rows[0], idx, g[0], n),
            ([MARK; 16], [99], [rat(MARK, 1); 16], 7)
        );
    }

    #[test]
    fn null_pointers() {
        let [d, _, a, _] = sets().map(|s| cv(&s));
        let (mut n, mut o, mut g) = (7, Dv { exponents: [9; 7] }, [[rat(MARK, 1); 16]]);
        let (nu, nm, dp, ap) = (
            core::ptr::null(),
            core::ptr::null_mut(),
            d.as_ptr(),
            a.as_ptr(),
        );
        let (np, gp, rp) = (core::ptr::null::<usize>(), g.as_mut_ptr(), [0, 2].as_ptr());
        let codes = [
            c!(f_prod(dp, 5, nu, 0, &raw mut o, ND)),
            c!(f_null(dp, 5, nm, 1, &raw mut n, ND)),
            c!(f_null(dp, 5, nm, 0, &raw mut n, ND)),
            c!(f_pi(ap, 3, np, 0, gp, 1, &raw mut n, ND)),
            c!(f_pi(ap, 3, rp, 2, gp, 1, NU, ND)),
        ];
        assert_eq!(codes, [771, 771, 771, 771, 1795]);
        assert_eq!((n, o.exponents, g[0]), (7, [9; 7], [rat(MARK, 1); 16]));
    }

    #[test]
    fn details_of_exact_functions() {
        let (a, one) = (cv(&sets()[2]), cv(&[Dim::LENGTH]));
        let (mut n, mut d) = (0, dirty());
        assert_eq!(c_rank(&one[..0], &mut n, &raw mut d), 257);
        check(&d, 257, "vars", "must hold 1 to 16 variables");
        let mut d = dirty();
        assert_eq!(c_pi(&a, &[0, 2], &mut [], &mut n, &raw mut d), 1281);
        check(&d, 1281, "out", "must hold n - rank groups");
        let mut d = dirty();
        // SAFETY: a null `vars` is refused before any read.
        let code = unsafe { f_rank(core::ptr::null(), 1, &raw mut n, &raw mut d) };
        assert_eq!(code, 259);
        check(&d, 259, "vars", "the pointer is null");
    }

    #[test]
    fn layouts_of_the_structs() {
        use core::mem::{align_of, offset_of, size_of};
        type E = RmDimensionalEchelon;
        assert_eq!((size_of::<Dv>(), align_of::<Dv>()), (28, 4));
        let rat_at = (size_of::<Rv>(), offset_of!(Rv, num), offset_of!(Rv, den));
        assert_eq!((rat_at, size_of::<E>()), ((16, 0, 8), 1832));
        let at = [offset_of!(E, entries), offset_of!(E, pivots)];
        assert_eq!(at, [0, 1792]);
        assert_eq!(
            (offset_of!(E, rank), offset_of!(E, variables)),
            (1820, 1824)
        );
    }
    #[test]
    #[rustfmt::skip]
    fn dimension_arithmetic() {
        let (a, b) = (dimension_of(&Dim::DENSITY), dimension_of(&Dim::SPEED));
        let mut out = a;
        assert_eq!(c!(rm_dimensional_dimension_product(&raw const a, &raw const b, &raw mut out, ND)), 0); assert_eq!(dimension(&out), Dim::DENSITY.product(Dim::SPEED).unwrap());
        assert_eq!(c!(rm_dimensional_dimension_quotient(&raw const a, &raw const b, &raw mut out, ND)), 0); assert_eq!(dimension(&out), Dim::DENSITY.quotient(Dim::SPEED).unwrap());
        for d in [a, b] {
            assert_eq!(c!(rm_dimensional_dimension_power(&raw const d, 3, &raw mut out, ND)), 0); assert_eq!(dimension(&out), dimension(&d).power(3).unwrap());
        }
        let (hi, lo, one) = (Dv { exponents: [i32::MAX; 7] }, Dv { exponents: [i32::MIN; 7] }, Dv { exponents: [1; 7] });
        let mark = out;
        assert_eq!(c!(rm_dimensional_dimension_product(&raw const hi, &raw const one, &raw mut out, ND)), 2); assert_eq!(c!(rm_dimensional_dimension_quotient(&raw const lo, &raw const one, &raw mut out, ND)), 2);
        assert_eq!(c!(rm_dimensional_dimension_power(&raw const hi, 2, &raw mut out, ND)), 2); assert_eq!(out, mark);
        let mut alias = a;
        assert_eq!(c!(rm_dimensional_dimension_product(&raw const alias, &raw const b, &raw mut alias, ND)), 0); assert_eq!(dimension(&alias), Dim::DENSITY.product(Dim::SPEED).unwrap());
    }
    #[test]
    #[rustfmt::skip]
    fn rational_arithmetic() {
        let (a, b, bad) = (rat(1, 2), rat(-2, 3), rat(1, 0));
        let mut out = rat(MARK, 1);
        let ops = [rm_dimensional_rational_checked_add, rm_dimensional_rational_checked_sub, rm_dimensional_rational_checked_mul, rm_dimensional_rational_checked_div];
        for (op, want) in ops.into_iter().zip([rat(-1, 6), rat(7, 6), rat(-1, 3), rat(-3, 4)]) {
            assert_eq!(c!(op(&raw const a, &raw const b, &raw mut out, ND)), 0); assert_eq!(out, want);
            let mut alias = rat(2, 4);
            assert_eq!(c!(op(&raw const alias, &raw const b, &raw mut alias, ND)), 0); assert_eq!(alias, want); assert_eq!(c!(op(&raw const bad, &raw const b, &raw mut out, ND)), 257); assert_eq!(c!(op(&raw const a, &raw const bad, &raw mut out, ND)), 513);
            assert_eq!(out, want);
        }
        assert_eq!(c!(rm_dimensional_rational_checked_neg(&raw const b, &raw mut out, ND)), 0); assert_eq!(out, rat(2, 3)); assert_eq!(c!(rm_dimensional_rational_new(2, -4, &raw mut out, ND)), 0); assert_eq!(out, rat(-1, 2));
        assert_eq!(c!(rm_dimensional_rational_new(1, 0, &raw mut out, ND)), 513); assert_eq!(c!(rm_dimensional_rational_checked_neg(&raw const bad, &raw mut out, ND)), 257);
        assert_eq!(c!(rm_dimensional_rational_checked_div(&raw const a, &rat(0, 1), &raw mut out, ND)), 513); assert_eq!(c!(rm_dimensional_rational_checked_neg(&rat(i64::MIN, 1), &raw mut out, ND)), 2);
        assert_eq!(c!(rm_dimensional_rational_checked_add(&rat(i64::MAX, 1), &rat(1, 1), &raw mut out, ND)), 2); assert_eq!(c!(rm_dimensional_rational_checked_add(&raw const a, core::ptr::null(), &raw mut out, ND)), 515); assert_eq!(out, rat(-1, 2));
    }
    #[test]
    #[rustfmt::skip]
    fn notation_roundtrips_and_capacity() {
        for (d, want_len) in [(Dim::AREA, 3), (Dim::DIMENSIONLESS, 1), (Dim::EXPANSION_COEFFICIENT, 5), (Dim { exponents: [i32::MIN; 7] }, 98)] {
            let (d, mut out, mut n) = (dimension_of(&d), Dv { exponents: [9; 7] }, 999);
            let mut buf = [77; RM_DIMENSIONAL_TEXT_SIZE];
            for size in [0, want_len] {
                assert_eq!(c!(rm_dimensional_format_dimension(&raw const d, buf.as_mut_ptr(), size, &raw mut n, ND)), 513); assert_eq!((buf, n), ([77; RM_DIMENSIONAL_TEXT_SIZE], 999));
            }
            assert_eq!(c!(rm_dimensional_format_dimension(&raw const d, buf.as_mut_ptr(), want_len + 1, &raw mut n, ND)), 0);
            assert_eq!((n, buf[n]), (want_len, 0));
            if d == dimension_of(&Dim::AREA) { assert_eq!(text(&buf[..=n]), "L^2"); }
            if want_len == 1 { assert_eq!(text(&buf[..=n]), "1"); }
            assert_eq!(c!(rm_dimensional_parse_dimension(buf.as_ptr(), n, &raw mut out, ND)), 0);
            assert_eq!(out, d);
        }
    }
    #[test]
    #[rustfmt::skip]
    fn notation_errors_and_nulls() {
        let mut out = Dv { exponents: [9; 7] };
        let pressure = b"M*L^-1*T^-2";
        assert_eq!(c!(rm_dimensional_parse_dimension(pressure.as_ptr().cast(), pressure.len(), &raw mut out, ND)), 0);
        assert_eq!(dimension(&out), Dim::PRESSURE);
        for (s, code) in [(&b""[..], 257), (&b"Q"[..], 257), (&b"L^1.5"[..], 257), (&b"\xCE"[..], 257), (&b"L^2000000000 L^147483648"[..], 2)] {
            assert_eq!(c!(rm_dimensional_parse_dimension(s.as_ptr().cast(), s.len(), &raw mut out, ND)), code);
            assert_eq!(dimension(&out), Dim::PRESSURE);
        }
        let (mut buf, mut n) = ([77; 99], 999);
        assert_eq!(c!(rm_dimensional_format_dimension(&raw const out, core::ptr::null_mut(), 99, &raw mut n, ND)), 515);
        assert_eq!(c!(rm_dimensional_format_dimension(&raw const out, buf.as_mut_ptr(), 99, NU, ND)), 1027);
        for len in [0, 1] { assert_eq!(c!(rm_dimensional_parse_dimension(core::ptr::null(), len, &raw mut out, ND)), 259); }
        assert_eq!((buf, n, dimension(&out)), ([77; 99], 999, Dim::PRESSURE));
    }
    #[test]
    #[rustfmt::skip]
    fn catalog_fields_and_errors() {
        assert_eq!(rm_dimensional_catalog_len(), catalog().len());
        let marker = number_of(&catalog()[0]).unwrap();
        let (mut out, mut count) = (marker, 0);
        for (i, n) in catalog().iter().enumerate() {
            let Some(want) = number_of(n) else {
                let mark = out;
                assert_eq!(c!(rm_dimensional_catalog(i, &raw mut out, ND)), 5);
                assert_eq!(out, mark);
                assert_eq!(c!(rm_dimensional_find(n.symbol.as_ptr().cast(), n.symbol.len(), &raw mut out, ND)), 5);
                assert_eq!(out, mark);
                continue;
            };
            assert_eq!(c!(rm_dimensional_catalog(i, &raw mut out, ND)), 0);
            assert_eq!(out, want);
            assert_eq!(c!(rm_dimensional_find(n.symbol.as_ptr().cast(), n.symbol.len(), &raw mut out, ND)), 0);
            assert_eq!(out, want);
            assert_eq!((text(&out.symbol), text(&out.name), text(&out.function), text(&out.definition)), (n.symbol.into(), n.name.into(), n.function.into(), n.definition.into()));
            assert_eq!((out.denominator, out.factor_count), (n.denominator, i32::try_from(n.factors.len()).unwrap()));
            for (f, w) in out.factors.iter().zip(n.factors) { assert_eq!((dimension(&f.dimension), f.exponent, text(&f.name)), (w.dimension, w.exponent, w.name.into())); }
            for f in &out.factors[n.factors.len()..] { assert_eq!((f.dimension.exponents, f.exponent, f.name), ([0; 7], 0, [0; 8])); }
            count += 1;
        }
        assert!(count >= 23);
    }
    #[test]
    #[rustfmt::skip]
    fn catalog_errors() {
        const LONG_FACTOR: catalog::Factor = catalog::Factor { name: "12345678", dimension: Dim::LENGTH, exponent: 1 };
        let marker = number_of(&catalog()[0]).unwrap();
        let mut out = marker;
        assert_eq!(c!(rm_dimensional_catalog(catalog().len(), &raw mut out, ND)), 257);
        for s in [&b"re"[..], &b"Xx"[..], &b""[..], &b"\xFF"[..]] { assert_eq!(c!(rm_dimensional_find(s.as_ptr().cast(), s.len(), &raw mut out, ND)), 257); }
        assert_eq!(out, marker);
        assert_eq!(c!(rm_dimensional_catalog(0, core::ptr::null_mut(), ND)), 515);
        let n = catalog()[0];
        assert!(number_of(&catalog::Number { factors: &[LONG_FACTOR], ..n }).is_none());
        assert!(number_of(&catalog::Number { factors: &[catalog::Factor { name: "x", ..LONG_FACTOR }; 7], ..n }).is_none());
        for long in [catalog::Number { symbol: "12345678", ..n }, catalog::Number { name: "a name that is too long for the C struct", ..n }, catalog::Number { function: "a_function_that_is_too_long", ..n }, catalog::Number { definition: "a definition that is too long for the C struct", ..n }] { assert!(number_of(&long).is_none()); }
    }
    #[test]
    #[rustfmt::skip]
    fn catalog_struct_layouts() {
        use core::mem::{align_of, offset_of, size_of};
        type F = RmDimensionalFactor;
        type N = RmDimensionalNumber;
        assert_eq!((size_of::<F>(), align_of::<F>()), (40, 4));
        assert_eq!([offset_of!(F, dimension), offset_of!(F, exponent), offset_of!(F, name)], [0, 28, 32]);
        assert_eq!((size_of::<N>(), align_of::<N>()), (336, 4));
        assert_eq!([offset_of!(N, symbol), offset_of!(N, name), offset_of!(N, function), offset_of!(N, definition), offset_of!(N, denominator), offset_of!(N, factor_count), offset_of!(N, factors)], [0, 8, 40, 56, 88, 92, 96]);
    }
    #[test]
    #[rustfmt::skip]
    fn arithmetic_and_utf8_details() {
        let (mut out, mut d) = (rat(MARK, 1), dirty());
        assert_eq!(c!(rm_dimensional_rational_checked_add(&rat(1, 2), &rat(1, 0), &raw mut out, &raw mut d)), 513);
        check(&d, 513, "divisor", "must not be 0");
        assert_eq!(c!(rm_dimensional_rational_checked_add(&rat(1, 2), &rat(1, 0), &raw mut out, ND)), 513);
        assert_eq!(out, rat(MARK, 1));
        let mut out = Dv { exponents: [9; 7] };
        assert_eq!(c!(rm_dimensional_parse_dimension(b"\xCE".as_ptr().cast(), 1, &raw mut out, &raw mut d)), 257);
        check(&d, 257, "text", "the text is not valid UTF-8");
        assert_eq!(c!(rm_dimensional_parse_dimension(b"\xCE".as_ptr().cast(), 1, &raw mut out, ND)), 257);
        assert_eq!(out.exponents, [9; 7]);
    }
}
