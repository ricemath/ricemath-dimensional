//! The WebAssembly module of `ricemath-dimensional`: a plain C ABI with no import.
//!
//! The host writes the argument list (f64 values) at the address that `rm_dimensional_wasm_args`
//! gives, calls `rm_dimensional_wasm_call` (or the `_f32` form, which rounds each argument to
//! f32), and reads the result list and, after an error, the detail struct of the C library.
//! `call` is the safe core of the module and has no formula of its own.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_dimensional::{
    BASE_COUNT, Dimension, Error, Float, MAX_VARIABLES, Rational, catalog, convection, flow,
    forces, heat, mass, matrix, notation, nullspace, pi,
};
use ricemath_dimensional_capi::{Fault as CFault, RmDimensionalErrorDetail, fault_of};

/// The status of a call that the module refuses before the core runs.
pub const RM_DIMENSIONAL_WASM_BAD_CALL: i32 = 100;
/// The most values that an argument list holds.
pub const MAX_VALUES: usize = 16_777_216;

/// The array of the 0-ended names that follow.
macro_rules! names {
    ($($n:literal)+) => {
        [$($n),+]
    };
}

/// The function names; the index is the function number. The first 43 follow the export lines of
/// the C library; the last ten are the forces functions that the C library does not export.
pub const FUNCTION_NAMES: [&CStr; 53] = names! {
    c"reynolds" c"reynolds_kinematic" c"mach" c"froude" c"euler" c"strouhal" c"knudsen" c"weber"
    c"capillary" c"bond" c"prandtl" c"nusselt" c"biot" c"peclet" c"stanton" c"fourier" c"schmidt"
    c"sherwood" c"lewis" c"mass_peclet" c"grashof" c"rayleigh" c"richardson" c"eckert"
    c"echelon_form" c"rank" c"product_dimension" c"nullspace_basis" c"default_repeating"
    c"pi_groups" c"dimension_product" c"dimension_quotient" c"dimension_power" c"rational_new"
    c"rational_checked_add" c"rational_checked_sub" c"rational_checked_mul"
    c"rational_checked_div" c"rational_checked_neg" c"format_dimension" c"parse_dimension" c"find"
    c"catalog" c"archimedes" c"galilei" c"morton" c"ohnesorge" c"dean" c"rossby" c"ekman"
    c"cauchy" c"stokes_number" c"hartmann"
};

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is not valid: a wrong count, an unknown number or a list that is too long.
    BadCall(&'static str),
    /// The core gave an error; the fault holds the C code and the detail.
    Core(CFault),
}

/// Calls one scalar core function with exactly `N` arguments.
fn scalar<T: Float, const N: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    names: &[&str],
    f: impl FnOnce([T; N]) -> Result<T, Error>,
) -> Result<(), Fault> {
    let values = <[f64; N]>::try_from(args)
        .map_err(|_| Fault::BadCall("the argument count is wrong"))?
        .map(T::from_f64);
    let value = f(values).map_err(|e| Fault::Core(fault_of(&e, names)))?;
    out.push(value.to_f64());
    Ok(())
}

/// A scalar call: the core path and the argument names in order.
macro_rules! s {
    ($args:expr, $out:expr, $core:path, $($n:ident),+) => {
        scalar::<T, _>($args, $out, &[$(stringify!($n)),+], |[$($n),+]| $core($($n),+))
    };
}

/// The index of the catalog entry with the symbol in `args` (one byte for each value).
fn find_symbol(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut bytes = Vec::with_capacity(args.len());
    for a in args {
        let byte = (0..=255u8).find(|b| f64::from(*b).to_bits() == a.to_bits());
        bytes.push(byte.ok_or(Fault::BadCall("a symbol value is not a byte"))?);
    }
    let symbol =
        core::str::from_utf8(&bytes).map_err(|_| Fault::BadCall("the symbol is not text"))?;
    let found = catalog::find(symbol).map_err(|e| Fault::Core(fault_of(&e, &["symbol"])))?;
    let index = catalog().iter().position(|n| core::ptr::eq(n, found));
    let index = index.ok_or(Fault::BadCall("the entry is not in the catalog"))?;
    out.push(f64::from(u32::try_from(index).unwrap_or(u32::MAX)));
    Ok(())
}

/// Calls the function with the number `function`; the result values go to `out`.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number, a function of a later part or a list
/// above `MAX_VALUES`; `Fault::Core` for an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("the argument list is too long"));
    }
    let name = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i));
    let name = name
        .ok_or(Fault::BadCall("the function number is unknown"))?
        .to_bytes();
    match name {
        b"catalog" if args.is_empty() => {
            out.push(f64::from(
                u32::try_from(catalog().len()).unwrap_or(u32::MAX),
            ));
            Ok(())
        }
        b"catalog" => Err(Fault::BadCall("the argument count is wrong")),
        b"find" => find_symbol(args, out),
        b"grashof" => s!(args, out, convection::grashof, g, beta, dt, l, nu),
        b"rayleigh" => s!(args, out, convection::rayleigh, g, beta, dt, l, nu, alpha),
        b"richardson" => s!(args, out, convection::richardson, g, beta, dt, l, v),
        b"eckert" => s!(args, out, convection::eckert, v, cp, dt),
        b"reynolds" => s!(args, out, flow::reynolds, rho, v, l, mu),
        b"reynolds_kinematic" => s!(args, out, flow::reynolds_kinematic, v, l, nu),
        b"mach" => s!(args, out, flow::mach, v, c),
        b"froude" => s!(args, out, flow::froude, v, g, l),
        b"euler" => s!(args, out, flow::euler, dp, rho, v),
        b"strouhal" => s!(args, out, forces::strouhal, f, l, v),
        b"knudsen" => s!(args, out, forces::knudsen, lambda, l),
        b"weber" => s!(args, out, forces::weber, rho, v, l, sigma),
        b"capillary" => s!(args, out, forces::capillary, mu, v, sigma),
        b"bond" => s!(args, out, forces::bond, drho, g, l, sigma),
        b"archimedes" => s!(args, out, forces::archimedes, rho, drho, g, l, mu),
        b"galilei" => s!(args, out, forces::galilei, g, l, nu),
        b"morton" => s!(args, out, forces::morton, g, mu, drho, rho, sigma),
        b"ohnesorge" => s!(args, out, forces::ohnesorge, mu, rho, sigma, l),
        b"dean" => s!(args, out, forces::dean, rho, v, d, mu, dc),
        b"rossby" => s!(args, out, forces::rossby, v, f, l),
        b"ekman" => s!(args, out, forces::ekman, nu, f, l),
        b"cauchy" => s!(args, out, forces::cauchy, rho, v, k_bulk),
        b"stokes_number" => s!(args, out, forces::stokes_number, tau, v, l),
        b"hartmann" => s!(args, out, forces::hartmann, b, l, sigma_e, mu),
        _ => Err(Fault::BadCall("the function is added by a later part")),
    }
}

/// The state of the module: the lists and the detail of the last call.
struct State {
    /// The argument list that the host fills.
    args: Vec<f64>,
    /// The result list of the last call.
    result: Vec<f64>,
    /// The detail struct of the C library for the last call.
    detail: RmDimensionalErrorDetail,
}

/// A detail struct of a success: all zero.
const ZERO_DETAIL: RmDimensionalErrorDetail = RmDimensionalErrorDetail {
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

std::thread_local! {
    /// The one state of the thread.
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: ZERO_DETAIL })
    };
}

/// An address as a 32-bit WebAssembly pointer; 0 if it does not fit.
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

/// Runs `call` on the state and gives the status.
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State {
            args,
            result,
            detail,
        } = &mut *state;
        result.clear();
        *detail = ZERO_DETAIL;
        match call::<T>(function, args, result) {
            Ok(()) => 0,
            Err(Fault::BadCall(reason)) => {
                result.clear();
                detail.code = RM_DIMENSIONAL_WASM_BAD_CALL;
                for (d, b) in detail.reason.iter_mut().take(127).zip(reason.bytes()) {
                    *d = c_char::from_ne_bytes([b]);
                }
                RM_DIMENSIONAL_WASM_BAD_CALL
            }
            Err(Fault::Core(fault)) => {
                result.clear();
                *detail = fault.detail();
                detail.code
            }
        }
    })
}

/// Sizes the argument list to `count` values (all 0) and gives its address; 0 if `count` is
/// above `MAX_VALUES`. Call it again after each call that changes the count.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_args(count: u32) -> u32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        match usize::try_from(count) {
            Ok(n) if n <= MAX_VALUES => {
                state.args.clear();
                state.args.resize(n, 0.0);
                address(state.args.as_ptr())
            }
            _ => 0,
        }
    })
}

/// Calls function number `function` with f64 arithmetic; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Calls function number `function` with f32 arithmetic; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// The address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_result_ptr() -> u32 {
    STATE.with(|cell| address(cell.borrow().result.as_ptr()))
}

/// The number of values in the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(u32::MAX))
}

/// The address of the detail struct of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_error_ptr() -> u32 {
    STATE.with(|cell| address(&raw const cell.borrow().detail))
}

/// The number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(u32::MAX)
}

/// The address of the 0-ended name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_function_name(function: u32) -> u32 {
    let name = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i));
    name.map_or(0, |n| address(n.as_ptr()))
}

/// The address of the 0-ended name of a status, or 0 for an unknown status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_status_name(status: i32) -> u32 {
    let name = match status {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        RM_DIMENSIONAL_WASM_BAD_CALL => c"bad_call",
        _ => return 0,
    };
    address(name.as_ptr())
}

/// The version text of the module, 0-ended.
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");

/// The address of the 0-ended version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_version() -> u32 {
    address(VERSION.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_dimensional_capi::error_code;

    /// The function number of `name`.
    fn number(name: &str) -> u32 {
        let at = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes());
        at.and_then(|i| u32::try_from(i).ok()).unwrap_or(u32::MAX)
    }

    /// The bits of the first result value of a call, or `None` after an error.
    fn bits<T: Float>(name: &str, args: &[f64]) -> Option<u64> {
        let mut out = Vec::new();
        call::<T>(number(name), args, &mut out).ok()?;
        out.first().map(|x| x.to_bits())
    }

    /// The call gives the bits of the core called directly, for f64 and for f32.
    macro_rules! same {
        ($m:ident, $f:ident, $($v:expr),+) => {
            check(
                stringify!($f),
                &[$($v),+],
                $m::$f::<f64>($($v),+).ok().map(f64::to_bits),
                $m::$f::<f32>($(<f32 as Float>::from_f64($v)),+).ok().map(|x| x.to_f64().to_bits()),
            )
        };
    }

    /// The call gives the wanted bits (`Some`) in f64 and in f32.
    fn check(name: &str, args: &[f64], want64: Option<u64>, want32: Option<u64>) {
        assert!(
            want64.is_some() && bits::<f64>(name, args) == want64,
            "{name} f64"
        );
        assert!(
            want32.is_some() && bits::<f32>(name, args) == want32,
            "{name} f32"
        );
    }

    #[test]
    fn each_function_gives_the_core_bits() {
        same!(convection, grashof, 2.0, 3.0, 5.0, 7.0, 11.0);
        same!(convection, rayleigh, 2.0, 3.0, 5.0, 7.0, 11.0, 13.0);
        same!(convection, richardson, 2.0, 3.0, 5.0, 7.0, 11.0);
        same!(convection, eckert, 2.0, 3.0, 5.0);
        same!(flow, reynolds, 2.0, 3.0, 5.0, 7.0);
        same!(flow, reynolds_kinematic, 2.0, 3.0, 5.0);
        same!(flow, mach, 2.0, 3.0);
        same!(flow, froude, 2.0, 3.0, 5.0);
        same!(flow, euler, 2.0, 3.0, 5.0);
        same!(forces, strouhal, 2.0, 3.0, 5.0);
        same!(forces, knudsen, 2.0, 3.0);
        same!(forces, weber, 2.0, 3.0, 5.0, 7.0);
        same!(forces, capillary, 2.0, 3.0, 5.0);
        same!(forces, bond, 2.0, 3.0, 5.0, 7.0);
        same!(forces, archimedes, 2.0, 3.0, 5.0, 7.0, 11.0);
        same!(forces, galilei, 2.0, 3.0, 5.0);
        same!(forces, morton, 2.0, 3.0, 5.0, 7.0, 11.0);
        same!(forces, ohnesorge, 2.0, 3.0, 5.0, 7.0);
        same!(forces, dean, 2.0, 3.0, 5.0, 7.0, 11.0);
        same!(forces, rossby, 2.0, 3.0, 5.0);
        same!(forces, ekman, 2.0, 3.0, 5.0);
        same!(forces, cauchy, 2.0, 3.0, 5.0);
        same!(forces, stokes_number, 2.0, 3.0, 5.0);
        same!(forces, hartmann, 2.0, 3.0, 5.0, 7.0);
    }

    #[test]
    fn catalog_and_find_give_the_core_answers() {
        let mut out = Vec::new();
        assert!(call::<f64>(number("catalog"), &[], &mut out).is_ok());
        assert_eq!(
            out,
            [f64::from(u32::try_from(catalog().len()).unwrap_or(0))]
        );
        let first = catalog().first().map_or("", |n| n.symbol);
        let args: Vec<f64> = first.bytes().map(f64::from).collect();
        let mut out = Vec::new();
        assert!(call::<f64>(number("find"), &args, &mut out).is_ok());
        assert_eq!(out, [0.0]);
    }

    /// The fault of a call that the core refuses, as the detail struct.
    fn core_detail(name: &str, args: &[f64]) -> Option<RmDimensionalErrorDetail> {
        match call::<f64>(number(name), args, &mut Vec::new()) {
            Err(Fault::Core(f)) => Some(f.detail()),
            _ => None,
        }
    }

    /// The text of a detail field.
    fn text(field: &[c_char]) -> String {
        field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| char::from(c.to_ne_bytes()[0]))
            .collect()
    }

    #[test]
    fn a_core_error_gives_its_c_code_and_field() {
        let cases: [(&str, &[f64], &[&str], Error); 3] = [
            (
                "grashof",
                &[1.0, 1.0, 1.0, 1.0, 0.0],
                &["g", "beta", "dt", "l", "nu"],
                convection::grashof(1.0, 1.0, 1.0, 1.0, 0.0)
                    .err()
                    .unwrap_or(Error::NoValue { reason: "" }),
            ),
            (
                "reynolds",
                &[1.0, 1.0, 1.0, 0.0],
                &["rho", "v", "l", "mu"],
                flow::reynolds(1.0, 1.0, 1.0, 0.0)
                    .err()
                    .unwrap_or(Error::NoValue { reason: "" }),
            ),
            (
                "weber",
                &[1.0, 1.0, 1.0, 0.0],
                &["rho", "v", "l", "sigma"],
                forces::weber(1.0, 1.0, 1.0, 0.0)
                    .err()
                    .unwrap_or(Error::NoValue { reason: "" }),
            ),
        ];
        for (name, args, names, e) in cases {
            let d = core_detail(name, args);
            assert_eq!(d.map(|d| d.code), Some(error_code(&e, names)), "{name}");
            assert!(
                d.is_some_and(|d| d.code != 0 && !text(&d.field).is_empty()),
                "{name}"
            );
        }
        let unknown = [f64::from(b'?'), f64::from(b'?'), f64::from(b'?')];
        let d = core_detail("find", &unknown);
        assert!(d.is_some_and(|d| d.code != 0), "find");
    }

    #[test]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        for (function, count) in [
            (number("mach"), 3),
            (number("mach"), 0),
            (9999, 2),
            (number("prandtl"), 3),
        ] {
            rm_dimensional_wasm_args(count);
            assert_eq!(
                rm_dimensional_wasm_call(function),
                RM_DIMENSIONAL_WASM_BAD_CALL
            );
            assert_eq!(
                rm_dimensional_wasm_call_f32(function),
                RM_DIMENSIONAL_WASM_BAD_CALL
            );
            assert_eq!(rm_dimensional_wasm_result_len(), 0);
        }
        let mut out = Vec::new();
        let long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(
            call::<f64>(number("mach"), &long, &mut out),
            Err(Fault::BadCall(_))
        ));
        assert_eq!(out, Vec::<f64>::new());
    }

    #[test]
    fn function_names_follow_the_c_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<&str> = source
            .lines()
            .filter(|l| l.starts_with("export"))
            .filter_map(|l| l.split(", rm_dimensional_").nth(1))
            .filter_map(|rest| rest.split(',').next())
            .collect();
        assert_eq!(names.len(), 43);
        assert_eq!(FUNCTION_NAMES.len(), names.len() + 10);
        for (name, c_name) in FUNCTION_NAMES.iter().zip(&names) {
            assert_eq!(name.to_bytes(), c_name.as_bytes());
        }
        assert_eq!(rm_dimensional_wasm_function_count(), 53);
    }
}
