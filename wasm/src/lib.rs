//! The WebAssembly module of `ricemath-dimensional`: a plain C ABI with no import.
//!
//! The host writes the argument list (f64 values) at the address that `rm_dimensional_wasm_args`
//! gives, calls `rm_dimensional_wasm_call` (or the `_f32` form, which rounds each argument to
//! f32), and reads the result list and, after an error, the detail struct of the C library.
//! `call` is the safe core of the module and has no formula of its own.
mod number_forms;

use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_dimensional::{
    BASE_COUNT, Dimension, Error, Float, Fraction, MAX_VARIABLES, catalog, convection, flow,
    forces, heat, mass, matrix, notation, nullspace, pi,
    uncertain::{Propagated, UncertainError},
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

/// The function names; the index is the function number. The first 61 follow the export lines of
/// the C library; the last four are repeating-set and pi functions that the C library does not
/// export.
pub const FUNCTION_NAMES: [&CStr; 107] = names! {
    c"reynolds" c"reynolds_kinematic" c"mach" c"froude" c"euler" c"strouhal" c"knudsen" c"weber"
    c"capillary" c"bond" c"prandtl" c"nusselt" c"biot" c"peclet" c"stanton" c"fourier" c"schmidt"
    c"sherwood" c"lewis" c"mass_peclet" c"grashof" c"rayleigh" c"richardson" c"eckert"
    c"echelon_form" c"rank" c"product_dimension" c"nullspace_basis" c"default_repeating"
    c"pi_groups" c"dimension_product" c"dimension_quotient" c"dimension_power" c"rational_new"
    c"rational_checked_add" c"rational_checked_sub" c"rational_checked_mul"
    c"rational_checked_div" c"rational_checked_neg" c"format_dimension" c"parse_dimension" c"find"
    c"catalog" c"archimedes" c"galilei" c"morton" c"ohnesorge" c"dean" c"rossby" c"ekman"
    c"cauchy" c"stokes_number" c"hartmann" c"jakob" c"stefan" c"graetz" c"boiling" c"damkohler"
    c"thiele_modulus" c"mass_stanton" c"mass_biot" c"repeating_by_preference"
    c"is_repeating_set" c"pi_value" c"prototype_value"
    c"grashof_propagate" c"rayleigh_propagate" c"richardson_propagate" c"eckert_propagate"
    c"reynolds_propagate" c"reynolds_kinematic_propagate" c"mach_propagate" c"froude_propagate"
    c"euler_propagate" c"strouhal_propagate" c"knudsen_propagate" c"weber_propagate"
    c"capillary_propagate" c"bond_propagate" c"archimedes_propagate" c"galilei_propagate"
    c"morton_propagate" c"ohnesorge_propagate" c"dean_propagate" c"rossby_propagate"
    c"ekman_propagate" c"cauchy_propagate" c"stokes_number_propagate" c"hartmann_propagate"
    c"prandtl_propagate" c"nusselt_propagate" c"biot_propagate" c"peclet_propagate"
    c"stanton_propagate" c"fourier_propagate" c"jakob_propagate" c"stefan_propagate"
    c"graetz_propagate" c"boiling_propagate" c"schmidt_propagate" c"sherwood_propagate"
    c"lewis_propagate" c"mass_peclet_propagate" c"damkohler_propagate" c"thiele_modulus_propagate"
    c"mass_stanton_propagate" c"mass_biot_propagate"
};

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is not valid: a wrong count, an unknown number or a list that is too long.
    BadCall(&'static str),
    /// The core gave an error; the fault holds the C code and the detail.
    Core(CFault),
    /// An uncertainty fault: the C code (6 bad deviation with the 1-based input place, 8 no
    /// valid linear uncertainty), the field and the reason.
    Uncertain(i32, &'static str, &'static str),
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
        scalar::<T, { [$(stringify!($n)),+].len() }>($args, $out, &[$(stringify!($n)),+], |[$($n),+]| $core($($n),+))
    };
}

/// Propagates independent deviations through one core function with `N` inputs. The argument
/// list holds the `N` values and then the `N` deviations. The result list holds the value, the
/// deviation, the warning place (0 for none, else the 1-based input place) and the `N` gradient
/// entries.
fn propagated<T: Float, const N: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    names: &[&'static str],
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> Result<(), Fault> {
    let (left, right) = args.split_at_checked(N).ok_or(COUNT)?;
    let values = <[f64; N]>::try_from(left)
        .map_err(|_| COUNT)?
        .map(T::from_f64);
    let spread = <[f64; N]>::try_from(right)
        .map_err(|_| COUNT)?
        .map(T::from_f64);
    let r = f(values, spread, None).map_err(|e| match e {
        UncertainError::Plain(plain) => Fault::Core(fault_of(&plain, names)),
        UncertainError::BadStdDev { input } => {
            let place = names.iter().position(|n| *n == input).map_or(0, |p| p + 1);
            let at = i32::try_from(place).unwrap_or(0);
            Fault::Uncertain(
                6 + 256 * at,
                input,
                "a standard deviation is negative, infinite or NaN",
            )
        }
        UncertainError::Unavailable(u) => Fault::Uncertain(8, "", u.reason),
        _ => Fault::Uncertain(7, "corr", "the correlation matrix is not valid"),
    })?;
    out.push(r.output.value.to_f64());
    out.push(r.output.std_dev.to_f64());
    let place = r
        .output
        .warning
        .and_then(|w| names.iter().position(|n| *n == w.input))
        .map_or(0, |p| p + 1);
    out.push(f64::from(u32::try_from(place).unwrap_or(0)));
    out.extend(r.gradient.iter().map(|g| g.to_f64()));
    Ok(())
}

/// A propagation call: the core path and the argument names in order.
macro_rules! u {
    ($args:expr, $out:expr, $core:path, $($n:ident),+) => {
        propagated::<T, { [$(stringify!($n)),+].len() }>($args, $out, &[$(stringify!($n)),+], |v, d, c| $core(v, d, c))
    };
}

/// A core error as a fault; `names` are the parameter names in order.
fn core<R>(r: Result<R, Error>, names: &[&str]) -> Result<R, Fault> {
    r.map_err(|e| Fault::Core(fault_of(&e, names)))
}

/// The wrong-count fault.
const COUNT: Fault = Fault::BadCall("the argument count is wrong");

/// An integer value of an argument (at most 2^53 in magnitude).
fn int(x: f64) -> Result<i64, Fault> {
    let m = x.abs();
    if !m.is_finite() || m.trunc().to_bits() != m.to_bits() || m > 9_007_199_254_740_992.0 {
        return Err(Fault::BadCall("a value is not an integer"));
    }
    let (mut rest, mut v) = (m, 0_i64);
    for k in (0..53_i32).rev() {
        let p = 2.0_f64.powi(k);
        if rest >= p {
            rest -= p;
            v |= 1_i64 << k;
        }
    }
    Ok(if x < 0.0 { -v } else { v })
}

/// A count or index value of an argument.
fn index(x: f64) -> Result<usize, Fault> {
    usize::try_from(int(x)?).map_err(|_| Fault::BadCall("a value is not an index"))
}

/// An integer of the result list; it must be exact in an `f64` (at most 2^53 in magnitude).
fn out_int(v: i64) -> Result<f64, Fault> {
    let m = v.unsigned_abs();
    let (hi, lo) = (u32::try_from(m >> 32), u32::try_from(m & 0xFFFF_FFFF));
    match (hi, lo) {
        (Ok(hi), Ok(lo)) if m <= 1 << 53 => {
            let x = f64::from(hi) * 4_294_967_296.0 + f64::from(lo);
            Ok(if v < 0 { -x } else { x })
        }
        _ => Err(Fault::BadCall("a result value is too large")),
    }
}

/// The dimensions that the values give: 7 exponents for each.
fn dims(values: &[f64]) -> Result<Vec<Dimension>, Fault> {
    let mut vars = Vec::with_capacity(values.len() / BASE_COUNT);
    for chunk in values.chunks(BASE_COUNT) {
        let mut exponents = [0_i32; BASE_COUNT];
        if chunk.len() != BASE_COUNT {
            return Err(COUNT);
        }
        for (e, x) in exponents.iter_mut().zip(chunk) {
            *e = i32::try_from(int(*x)?).map_err(|_| Fault::BadCall("an exponent is too large"))?;
        }
        vars.push(Dimension { exponents });
    }
    Ok(vars)
}

/// Splits `[n, 7 n dimension values, rest...]` into the dimensions and the rest.
fn head(args: &[f64]) -> Result<(Vec<Dimension>, &[f64]), Fault> {
    let n = index(*args.first().ok_or(COUNT)?)?;
    let end = n.checked_mul(BASE_COUNT).and_then(|m| m.checked_add(1));
    let body = args.get(1..end.ok_or(COUNT)?).ok_or(COUNT)?;
    Ok((
        dims(body)?,
        args.get(end.unwrap_or(1)..).unwrap_or_default(),
    ))
}

/// The values as indices.
fn indices(values: &[f64]) -> Result<Vec<usize>, Fault> {
    values.iter().map(|x| index(*x)).collect()
}

/// A fraction from `i64` parts with the rules of this library: a divisor of 0 is invalid input,
/// and a reduced part that does not fit `i64` is `NoValue`.
fn exact(n: i64, d: i64) -> Result<Fraction, Error> {
    if d == 0 {
        return Err(Error::InvalidInput {
            name: "divisor",
            reason: "must not be 0",
        });
    }
    let no_fit = Error::NoValue {
        reason: "an exact result does not fit in its integer type",
    };
    let f = Fraction::new(i128::from(n), i128::from(d)).ok_or(no_fit)?;
    i64::try_from(f.numer()).map_err(|_| no_fit)?;
    i64::try_from(f.denom()).map_err(|_| no_fit)?;
    Ok(f)
}

/// The values as rationals: pairs of numerator and denominator.
fn rationals(values: &[f64]) -> Result<Vec<Fraction>, Fault> {
    let mut group = Vec::with_capacity(values.len() / 2);
    for pair in values.chunks(2) {
        let (n, d) = match pair {
            [n, d] => (int(*n)?, int(*d)?),
            _ => return Err(COUNT),
        };
        group.push(core(exact(n, d), &["group"])?);
    }
    Ok(group)
}

/// Splits `[k, 2 k group values, rest...]` into the group and the rest.
fn group_head(args: &[f64]) -> Result<(Vec<Fraction>, &[f64]), Fault> {
    let k = index(*args.first().ok_or(COUNT)?)?;
    let end = k
        .checked_mul(2)
        .and_then(|m| m.checked_add(1))
        .ok_or(COUNT)?;
    let body = args.get(1..end).ok_or(COUNT)?;
    Ok((rationals(body)?, args.get(end..).unwrap_or_default()))
}

/// The dimension exponents as result values.
fn push_dimension(out: &mut Vec<f64>, d: Dimension) {
    out.extend(d.exponents.iter().map(|e| f64::from(*e)));
}

/// The calls of the lists of dimensions: matrix, notation, nullspace and pi.
fn list_call(name: &[u8], args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match name {
        b"rank" => {
            let n = core(matrix::rank(&dims(args)?), &["vars"])?;
            out.push(out_int(i64::try_from(n).unwrap_or(i64::MAX))?);
        }
        b"product_dimension" => {
            let (vars, rest) = head(args)?;
            let exponents = rest
                .iter()
                .map(|x| int(*x))
                .collect::<Result<Vec<_>, _>>()?;
            let d = core(
                matrix::product_dimension(&vars, &exponents),
                &["vars", "exponents"],
            )?;
            push_dimension(out, d);
        }
        b"format_dimension" => {
            let (d, len) = match args {
                [rest @ .., len] if rest.len() == BASE_COUNT => (dims(rest)?, index(*len)?),
                _ => return Err(COUNT),
            };
            if len > MAX_VALUES {
                return Err(Fault::BadCall("the buffer is too long"));
            }
            let mut buf = vec![0_u8; len];
            let d = d.first().copied().ok_or(COUNT)?;
            let text = core(notation::format_dimension(d, &mut buf), &["d", "buf"])?;
            out.extend(text.bytes().map(f64::from));
        }
        b"parse_dimension" => {
            let bytes = args
                .iter()
                .map(|x| {
                    u8::try_from(int(*x)?).map_err(|_| Fault::BadCall("a text value is not a byte"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let text = core::str::from_utf8(&bytes)
                .map_err(|_| Fault::BadCall("the text is not UTF-8"))?;
            push_dimension(out, core(notation::parse_dimension(text), &["text"])?);
        }
        b"nullspace_basis" => {
            let vars = dims(args)?;
            let mut rows = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
            let count = core(
                nullspace::nullspace_basis(&vars, &mut rows),
                &["vars", "out"],
            )?;
            for row in rows.iter().take(count) {
                for v in row.iter().take(vars.len()) {
                    out.push(out_int(*v)?);
                }
            }
        }
        _ => return pi_call(name, args, out),
    }
    Ok(())
}

/// The calls of the lists of the pi module.
fn pi_call(name: &[u8], args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match name {
        b"default_repeating" => {
            let mut set = [0_usize; MAX_VARIABLES];
            let count = core(
                pi::default_repeating(&dims(args)?, &mut set),
                &["vars", "out"],
            )?;
            for i in set.iter().take(count) {
                out.push(out_int(i64::try_from(*i).unwrap_or(i64::MAX))?);
            }
        }
        b"repeating_by_preference" => {
            let (vars, rest) = head(args)?;
            let mut set = [0_usize; MAX_VARIABLES];
            let r = pi::repeating_by_preference(&vars, &indices(rest)?, &mut set);
            for i in set.iter().take(core(r, &["vars", "order", "out"])?) {
                out.push(out_int(i64::try_from(*i).unwrap_or(i64::MAX))?);
            }
        }
        b"is_repeating_set" => {
            let (vars, rest) = head(args)?;
            let ok = core(
                pi::is_repeating_set(&vars, &indices(rest)?),
                &["vars", "repeating"],
            )?;
            out.push(f64::from(u8::from(ok)));
        }
        _ => {
            let (vars, rest) = head(args)?;
            let mut rows = [[Fraction::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
            let r = pi::pi_groups(&vars, &indices(rest)?, &mut rows);
            let count = core(r, &["vars", "repeating", "out"])?;
            for row in rows.iter().take(count) {
                for q in row.iter().take(vars.len()) {
                    out.push(out_int(i64::try_from(q.numer()).map_err(|_| COUNT)?)?);
                    out.push(out_int(i64::try_from(q.denom()).map_err(|_| COUNT)?)?);
                }
            }
        }
    }
    Ok(())
}

/// The calls of `pi_value` and `prototype_value`: `[k, 2 k group values, values...]`.
fn value_call<T: Float>(name: &[u8], args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let (group, rest) = group_head(args)?;
    let k = group.len();
    let t = |s: &[f64]| s.iter().map(|x| T::from_f64(*x)).collect::<Vec<T>>();
    let value = if name == b"pi_value" {
        if rest.len() != k {
            return Err(COUNT);
        }
        core(pi::pi_value(&group, &t(rest)), &["group", "values"])?
    } else {
        let (model, tail) = rest.split_at_checked(k).ok_or(COUNT)?;
        let (prototype, tail) = tail.split_at_checked(k).ok_or(COUNT)?;
        let unknown = match tail {
            [u] => index(*u)?,
            _ => return Err(COUNT),
        };
        let r = pi::prototype_value(&group, &t(model), &t(prototype), unknown);
        core(r, &["group", "model", "prototype", "unknown"])?
    };
    out.push(value.to_f64());
    Ok(())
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
        b"prandtl" => s!(args, out, heat::prandtl, cp, mu, k),
        b"nusselt" => s!(args, out, heat::nusselt, h, l, k),
        b"biot" => s!(args, out, heat::biot, h, l, k),
        b"peclet" => s!(args, out, heat::peclet, v, l, alpha),
        b"stanton" => s!(args, out, heat::stanton, h, rho, v, cp),
        b"fourier" => s!(args, out, heat::fourier, alpha, t, l),
        b"jakob" => s!(args, out, heat::jakob, cp, dt, h_fg),
        b"stefan" => s!(args, out, heat::stefan, cp, dt, l_f),
        b"graetz" => s!(args, out, heat::graetz, v, d, x, alpha),
        b"boiling" => s!(args, out, heat::boiling, q, mass_flux, h_fg),
        b"schmidt" => s!(args, out, mass::schmidt, nu, d),
        b"sherwood" => s!(args, out, mass::sherwood, hm, l, d),
        b"lewis" => s!(args, out, mass::lewis, alpha, d),
        b"mass_peclet" => s!(args, out, mass::mass_peclet, v, l, d),
        b"damkohler" => s!(args, out, mass::damkohler, k, l, v),
        b"thiele_modulus" => s!(args, out, mass::thiele_modulus, l, k, d),
        b"mass_stanton" => s!(args, out, mass::mass_stanton, hm, v),
        b"mass_biot" => s!(args, out, mass::mass_biot, hm, l, d),
        n if n.ends_with(b"_propagate") => propagate_call::<T>(name, args, out),
        b"pi_value" | b"prototype_value" => value_call::<T>(name, args, out),
        b"rank"
        | b"product_dimension"
        | b"format_dimension"
        | b"parse_dimension"
        | b"nullspace_basis"
        | b"default_repeating"
        | b"repeating_by_preference"
        | b"is_repeating_set"
        | b"pi_groups" => list_call(name, args, out),
        _ => Err(Fault::BadCall("the function is added by a later part")),
    }
}

/// The propagation calls: the values and the deviations in, the value, the deviation, the
/// warning place and the gradient out.
fn propagate_call<T: Float>(name: &[u8], args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match name {
        b"grashof_propagate" => u!(args, out, convection::grashof_propagate, g, beta, dt, l, nu),
        b"eckert_propagate" => u!(args, out, convection::eckert_propagate, v, cp, dt),
        b"reynolds_propagate" => u!(args, out, flow::reynolds_propagate, rho, v, l, mu),
        b"mach_propagate" => u!(args, out, flow::mach_propagate, v, c),
        b"froude_propagate" => u!(args, out, flow::froude_propagate, v, g, l),
        b"euler_propagate" => u!(args, out, flow::euler_propagate, dp, rho, v),
        b"strouhal_propagate" => u!(args, out, forces::strouhal_propagate, f, l, v),
        b"knudsen_propagate" => u!(args, out, forces::knudsen_propagate, lambda, l),
        b"weber_propagate" => u!(args, out, forces::weber_propagate, rho, v, l, sigma),
        b"capillary_propagate" => u!(args, out, forces::capillary_propagate, mu, v, sigma),
        b"bond_propagate" => u!(args, out, forces::bond_propagate, drho, g, l, sigma),
        b"archimedes_propagate" => u!(args, out, forces::archimedes_propagate, rho, drho, g, l, mu),
        b"galilei_propagate" => u!(args, out, forces::galilei_propagate, g, l, nu),
        b"morton_propagate" => u!(args, out, forces::morton_propagate, g, mu, drho, rho, sigma),
        b"ohnesorge_propagate" => u!(args, out, forces::ohnesorge_propagate, mu, rho, sigma, l),
        b"dean_propagate" => u!(args, out, forces::dean_propagate, rho, v, d, mu, dc),
        b"rossby_propagate" => u!(args, out, forces::rossby_propagate, v, f, l),
        b"ekman_propagate" => u!(args, out, forces::ekman_propagate, nu, f, l),
        b"cauchy_propagate" => u!(args, out, forces::cauchy_propagate, rho, v, k_bulk),
        b"stokes_number_propagate" => u!(args, out, forces::stokes_number_propagate, tau, v, l),
        b"hartmann_propagate" => u!(args, out, forces::hartmann_propagate, b, l, sigma_e, mu),
        _ => propagate_more::<T>(name, args, out),
    }
}

/// The propagation calls of the second half of the functions.
fn propagate_more<T: Float>(name: &[u8], args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match name {
        b"prandtl_propagate" => u!(args, out, heat::prandtl_propagate, cp, mu, k),
        b"nusselt_propagate" => u!(args, out, heat::nusselt_propagate, h, l, k),
        b"biot_propagate" => u!(args, out, heat::biot_propagate, h, l, k),
        b"peclet_propagate" => u!(args, out, heat::peclet_propagate, v, l, alpha),
        b"stanton_propagate" => u!(args, out, heat::stanton_propagate, h, rho, v, cp),
        b"fourier_propagate" => u!(args, out, heat::fourier_propagate, alpha, t, l),
        b"jakob_propagate" => u!(args, out, heat::jakob_propagate, cp, dt, h_fg),
        b"stefan_propagate" => u!(args, out, heat::stefan_propagate, cp, dt, l_f),
        b"graetz_propagate" => u!(args, out, heat::graetz_propagate, v, d, x, alpha),
        b"boiling_propagate" => u!(args, out, heat::boiling_propagate, q, mass_flux, h_fg),
        b"schmidt_propagate" => u!(args, out, mass::schmidt_propagate, nu, d),
        b"sherwood_propagate" => u!(args, out, mass::sherwood_propagate, hm, l, d),
        b"lewis_propagate" => u!(args, out, mass::lewis_propagate, alpha, d),
        b"mass_peclet_propagate" => u!(args, out, mass::mass_peclet_propagate, v, l, d),
        b"damkohler_propagate" => u!(args, out, mass::damkohler_propagate, k, l, v),
        b"thiele_modulus_propagate" => u!(args, out, mass::thiele_modulus_propagate, l, k, d),
        b"mass_stanton_propagate" => u!(args, out, mass::mass_stanton_propagate, hm, v),
        b"mass_biot_propagate" => u!(args, out, mass::mass_biot_propagate, hm, l, d),
        b"rayleigh_propagate" => u!(
            args,
            out,
            convection::rayleigh_propagate,
            g,
            beta,
            dt,
            l,
            nu,
            alpha
        ),
        b"richardson_propagate" => u!(
            args,
            out,
            convection::richardson_propagate,
            g,
            beta,
            dt,
            l,
            v
        ),
        b"reynolds_kinematic_propagate" => {
            u!(args, out, flow::reynolds_kinematic_propagate, v, l, nu)
        }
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
fn run_with(
    function: u32,
    invoke: impl FnOnce(u32, &[f64], &mut Vec<f64>) -> Result<(), Fault>,
) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State {
            args,
            result,
            detail,
        } = &mut *state;
        result.clear();
        *detail = ZERO_DETAIL;
        match invoke(function, args, result) {
            Ok(()) => 0,
            Err(Fault::BadCall(reason)) => {
                result.clear();
                detail.code = RM_DIMENSIONAL_WASM_BAD_CALL;
                for (d, b) in detail.reason.iter_mut().take(127).zip(reason.bytes()) {
                    *d = c_char::from_ne_bytes([b]);
                }
                RM_DIMENSIONAL_WASM_BAD_CALL
            }
            Err(Fault::Uncertain(code, field, reason)) => {
                result.clear();
                detail.code = code;
                for (d, b) in detail.field.iter_mut().take(31).zip(field.bytes()) {
                    *d = c_char::from_ne_bytes([b]);
                }
                for (d, b) in detail.reason.iter_mut().take(127).zip(reason.bytes()) {
                    *d = c_char::from_ne_bytes([b]);
                }
                code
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
    run_with(function, call::<f64>)
}

/// Calls function number `function` with f32 arithmetic; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_call_f32(function: u32) -> i32 {
    run_with(function, call::<f32>)
}

/// Calls a scalar ratio form with lossless i64 limbs; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dimensional_wasm_call_ratio(function: u32) -> i32 {
    run_with(function, |number, args, out| {
        let name = usize::try_from(number)
            .ok()
            .and_then(|i| FUNCTION_NAMES.get(i))
            .ok_or(Fault::BadCall("the function number is unknown"))?;
        number_forms::call(name.to_bytes(), args, out)
    })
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
        6 => c"bad_std_dev",
        7 => c"bad_correlation",
        8 => c"unavailable",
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
    fn heat_and_mass_functions_give_the_core_bits() {
        same!(heat, prandtl, 2.0, 3.0, 5.0);
        same!(heat, nusselt, 2.0, 3.0, 5.0);
        same!(heat, biot, 2.0, 3.0, 5.0);
        same!(heat, peclet, 2.0, 3.0, 5.0);
        same!(heat, stanton, 2.0, 3.0, 5.0, 7.0);
        same!(heat, fourier, 2.0, 3.0, 5.0);
        same!(heat, jakob, 2.0, 3.0, 5.0);
        same!(heat, stefan, 2.0, 3.0, 5.0);
        same!(heat, graetz, 2.0, 3.0, 5.0, 7.0);
        same!(heat, boiling, 2.0, 3.0, 5.0);
        same!(mass, schmidt, 2.0, 3.0);
        same!(mass, sherwood, 2.0, 3.0, 5.0);
        same!(mass, lewis, 2.0, 3.0);
        same!(mass, mass_peclet, 2.0, 3.0, 5.0);
        same!(mass, damkohler, 2.0, 3.0, 5.0);
        same!(mass, thiele_modulus, 2.0, 3.0, 5.0);
        same!(mass, mass_stanton, 2.0, 3.0);
        same!(mass, mass_biot, 2.0, 3.0, 5.0);
    }

    /// The values of a dimension list: the count, then 7 exponents for each.
    fn flat(list: &[Dimension]) -> Vec<f64> {
        let mut v = vec![f64::from(u32::try_from(list.len()).unwrap_or(0))];
        for d in list {
            v.extend(d.exponents.iter().map(|e| f64::from(*e)));
        }
        v
    }

    /// The result list of an f64 or f32 call; both must be equal.
    fn result(name: &str, args: &[f64]) -> Option<Vec<u64>> {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        call::<f64>(number(name), args, &mut a).ok()?;
        call::<f32>(number(name), args, &mut b).ok()?;
        let bits = |v: Vec<f64>| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        (bits(a.clone()) == bits(b)).then(|| bits(a))
    }

    /// The bits of a list of small integers.
    fn ints(v: &[i64]) -> Vec<u64> {
        v.iter()
            .map(|x| f64::from(i32::try_from(*x).unwrap_or(0)).to_bits())
            .collect()
    }

    #[test]
    fn list_functions_give_the_core_answers() {
        let vars = [Dimension::SPEED, Dimension::LENGTH, Dimension::DIFFUSIVITY];
        let base = flat(&vars);
        let plain = base.get(1..).unwrap_or_default();
        assert_eq!(result("rank", plain), Some(ints(&[2])));
        let mut product = base.clone();
        product.extend([1.0, 0.0, -1.0]);
        let want =
            matrix::product_dimension(&vars, &[1, 0, -1]).map(|d| d.exponents.map(i64::from));
        assert_eq!(
            result("product_dimension", &product),
            want.ok().map(|e| ints(&e))
        );
        let d = notation::parse_dimension("L T^-1").map(|d| d.exponents.map(i64::from));
        let text: Vec<f64> = "L T^-1".bytes().map(f64::from).collect();
        assert_eq!(result("parse_dimension", &text), d.ok().map(|e| ints(&e)));
        let mut format = flat(&[Dimension::SPEED]);
        format.remove(0);
        format.push(64.0);
        let mut buf = [0_u8; 64];
        let want = notation::format_dimension(Dimension::SPEED, &mut buf)
            .map(|s| s.bytes().map(i64::from).collect::<Vec<_>>());
        assert_eq!(
            result("format_dimension", &format),
            want.ok().map(|b| ints(&b))
        );
        let mut rows = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
        let count = nullspace::nullspace_basis(&vars, &mut rows).unwrap_or(0);
        let flat_rows: Vec<i64> = rows
            .iter()
            .take(count)
            .flat_map(|r| r.iter().take(3).copied())
            .collect();
        assert_eq!(result("nullspace_basis", plain), Some(ints(&flat_rows)));
        let mut set = [0_usize; MAX_VARIABLES];
        let count = pi::default_repeating(&vars, &mut set).unwrap_or(0);
        let want: Vec<i64> = set
            .iter()
            .take(count)
            .filter_map(|i| i64::try_from(*i).ok())
            .collect();
        assert_eq!(result("default_repeating", plain), Some(ints(&want)));
        let mut preference = base.clone();
        preference.extend([2.0, 1.0, 0.0]);
        let r = pi::repeating_by_preference(&vars, &[2, 1, 0], &mut set).unwrap_or(0);
        let want: Vec<i64> = set
            .iter()
            .take(r)
            .filter_map(|i| i64::try_from(*i).ok())
            .collect();
        assert_eq!(
            result("repeating_by_preference", &preference),
            Some(ints(&want))
        );
        let mut repeating = base.clone();
        repeating.extend([0.0, 1.0]);
        let ok = pi::is_repeating_set(&vars, &[0, 1]).unwrap_or(false);
        assert_eq!(
            result("is_repeating_set", &repeating),
            Some(ints(&[i64::from(ok)]))
        );
        let mut grid = [[Fraction::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
        let count = pi::pi_groups(&vars, &[0, 1], &mut grid).unwrap_or(0);
        let want: Vec<i64> = grid
            .iter()
            .take(count)
            .flat_map(|r| {
                r.iter().take(3).flat_map(|q| {
                    [q.numer(), q.denom()].map(|v| i64::try_from(v).unwrap_or(i64::MAX))
                })
            })
            .collect();
        assert!(count > 0);
        assert_eq!(result("pi_groups", &repeating), Some(ints(&want)));
    }

    #[test]
    fn pi_value_and_prototype_value_give_the_core_bits() {
        let group = [Fraction::ONE, Fraction::from_int(-1)];
        let head = [2.0, 1.0, 1.0, -1.0, 1.0];
        let mut pi_args = head.to_vec();
        pi_args.extend([8.0, 2.0]);
        let want64 = pi::pi_value(&group, &[8.0_f64, 2.0]).map(f64::to_bits).ok();
        let want32 = pi::pi_value(&group, &[8.0_f32, 2.0])
            .map(|x| f64::from(x).to_bits())
            .ok();
        check("pi_value", &pi_args, want64, want32);
        let mut proto = head.to_vec();
        proto.extend([2.0, 4.0, 1.0, 8.0, 0.0]);
        let want64 = pi::prototype_value(&group, &[2.0_f64, 4.0], &[1.0, 8.0], 0)
            .map(f64::to_bits)
            .ok();
        let want32 = pi::prototype_value(&group, &[2.0_f32, 4.0], &[1.0, 8.0], 0)
            .map(|x| f64::from(x).to_bits())
            .ok();
        check("prototype_value", &proto, want64, want32);
    }

    #[test]
    fn a_core_error_of_each_module_gives_its_code_and_field() {
        let rank_error = matrix::rank(&[])
            .err()
            .unwrap_or(Error::NoValue { reason: "" });
        let cases: [(&str, Vec<f64>, &[&str], Error); 4] = [
            (
                "prandtl",
                vec![1.0, 1.0, 0.0],
                &["cp", "mu", "k"],
                heat::prandtl(1.0, 1.0, 0.0)
                    .err()
                    .unwrap_or(Error::NoValue { reason: "" }),
            ),
            (
                "schmidt",
                vec![1.0, 0.0],
                &["nu", "d"],
                mass::schmidt(1.0, 0.0)
                    .err()
                    .unwrap_or(Error::NoValue { reason: "" }),
            ),
            ("rank", vec![], &["vars"], rank_error),
            (
                "pi_value",
                vec![0.0],
                &["group", "values"],
                pi::pi_value::<f64>(&[], &[])
                    .err()
                    .unwrap_or(Error::NoValue { reason: "" }),
            ),
        ];
        for (name, args, names, e) in cases {
            let d = core_detail(name, &args);
            assert_eq!(d.map(|d| d.code), Some(error_code(&e, names)), "{name}");
            assert!(
                d.is_some_and(|d| d.code != 0 && !text(&d.field).is_empty()),
                "{name}"
            );
        }
    }

    #[test]
    fn a_wrong_count_of_a_new_function_gives_100() {
        for name in [
            "jakob",
            "mass_biot",
            "rank",
            "prototype_value",
            "format_dimension",
        ] {
            rm_dimensional_wasm_args(1);
            let function = number(name);
            assert_eq!(
                rm_dimensional_wasm_call(function),
                RM_DIMENSIONAL_WASM_BAD_CALL,
                "{name}"
            );
            assert_eq!(
                rm_dimensional_wasm_call_f32(function),
                RM_DIMENSIONAL_WASM_BAD_CALL,
                "{name}"
            );
            assert_eq!(rm_dimensional_wasm_result_len(), 0, "{name}");
        }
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
            (number("prandtl"), 2),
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
        // The batch calls of this language come with its own task.
        let pending = ["reynolds", "mach", "prandtl", "nusselt"]
            .map(|name| format!("{name}_batch"));
        let names: Vec<&str> = source
            .lines()
            .filter(|l| l.starts_with("export"))
            .filter_map(|l| l.split(", rm_dimensional_").nth(1))
            .filter_map(|rest| rest.split(',').next())
            .filter(|name| !pending.iter().any(|p| p.as_str() == *name))
            .collect();
        assert_eq!(names.len(), 65);
        for (name, c_name) in FUNCTION_NAMES.iter().zip(&names) {
            assert_eq!(name.to_bytes(), c_name.as_bytes());
        }
        assert_eq!(FUNCTION_NAMES.len(), names.len() + 42);
        assert_eq!(rm_dimensional_wasm_function_count(), 107);
    }
}
