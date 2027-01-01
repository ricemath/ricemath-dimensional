//! Batch calls: one plain `f64` function applied to each row of a table.
//!
//! `<name>_batch` takes one slice for each input and writes into a result slice of the caller.
//! It does not allocate. Each element is the plain function: same bits, no fused multiply-add,
//! no reordered sum. An element with an invalid input (or an overflow) gets NaN. The call
//! returns `Ok(None)` when every element is valid, else `Ok(Some((index, error)))` with the
//! first failing index and the error of the plain function. A slice of the wrong length gives
//! `Err(Error::InvalidInput)` and writes nothing.

use crate::error::{Error, invalid};

/// The first failing row of a batch: its index and the error of the plain function.
///
/// # Examples
/// ```
/// use ricemath_dimensional::batch::FirstFailure;
/// let none: FirstFailure = None;
/// assert!(none.is_none());
/// ```
pub type FirstFailure = Option<(usize, Error)>;

macro_rules! batch_fn {
    ($(#[$m:meta])* $name:ident => $plain:path, ($($arg:ident),+)) => {
        $(#[$m])*
        ///
        /// # Errors
        /// [`Error::InvalidInput`] when a slice length differs from the length of `out`.
        pub fn $name($($arg: &[f64],)+ out: &mut [f64]) -> Result<FirstFailure, Error> {
            $(
                if $arg.len() != out.len() {
                    return Err(invalid(stringify!($arg), "length differs from the result slice"));
                }
            )+
            let mut first: FirstFailure = None;
            for (i, slot) in out.iter_mut().enumerate() {
                match $plain($($arg[i]),+) {
                    Ok(v) => *slot = v,
                    Err(e) => {
                        *slot = f64::NAN;
                        if first.is_none() {
                            first = Some((i, e));
                        }
                    }
                }
            }
            Ok(first)
        }
    };
}

batch_fn!(
    /// [`reynolds`](crate::reynolds) for each row: `rho`, `v`, `l`, `mu`.
    reynolds_batch => crate::flow::reynolds, (rho, v, l, mu)
);
batch_fn!(
    /// [`mach`](crate::mach) for each row: `v`, `c`.
    mach_batch => crate::flow::mach, (v, c)
);
batch_fn!(
    /// [`prandtl`](crate::prandtl) for each row: `cp`, `mu`, `k`.
    prandtl_batch => crate::heat::prandtl, (cp, mu, k)
);
batch_fn!(
    /// [`nusselt`](crate::nusselt) for each row: `h`, `l`, `k`.
    nusselt_batch => crate::heat::nusselt, (h, l, k)
);
