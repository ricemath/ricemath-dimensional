//! Conversions of the Python arguments: slices through the buffer protocol, and the error map.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyIndexError, PyValueError};
use pyo3::prelude::*;
use ricemath_dimensional::{Dimension, Error, Fraction};

/// The exception of the core error `e`, through the one mapping function of the module.
pub(crate) fn raise(m: &Bound<'_, PyModule>, e: &Error) -> PyErr {
    match crate::to_py_err(m, e) {
        Ok(err) | Err(err) => err,
    }
}

/// The items of the slice `obj`: through the buffer protocol when its item type is `T`, else
/// item by item with `item`, as the ctypes layer reads a sequence.
pub(crate) fn items<T: Element>(
    obj: &Bound<'_, PyAny>,
    item: fn(&Bound<'_, PyAny>) -> PyResult<T>,
) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        return buffer.to_vec(obj.py());
    }
    obj.try_iter()?.map(|x| item(&x?)).collect()
}

/// The f64 items of the slice `obj`.
pub(crate) fn floats64(obj: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    items(obj, |x| x.extract::<f64>())
}

/// The f32 items of the slice `obj`.
pub(crate) fn floats32(obj: &Bound<'_, PyAny>) -> PyResult<Vec<f32>> {
    items(obj, |x| x.extract::<f32>())
}

/// The integer items of the slice `obj`.
pub(crate) fn integers(obj: &Bound<'_, PyAny>) -> PyResult<Vec<i64>> {
    items(obj, |x| x.extract::<i64>())
}

/// The index `i`, or `usize::MAX` (an index that no slice has) for a negative `i`.
pub(crate) fn index(i: i64) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

/// A capacity: the ctypes layer raises `ValueError` for a negative one.
pub(crate) fn capacity(n: i64) -> PyResult<usize> {
    usize::try_from(n).map_err(|_| PyValueError::new_err("capacity must not be negative"))
}

/// The dimension of the up to seven exponents of `obj` (missing exponents are zero).
pub(crate) fn dimension(obj: &Bound<'_, PyAny>) -> PyResult<Dimension> {
    let mut exponents = [0_i32; 7];
    let mut slots = exponents.iter_mut();
    for x in obj.try_iter()? {
        let slot = slots
            .next()
            .ok_or_else(|| PyIndexError::new_err("invalid index"))?;
        *slot = x?.extract::<i32>()?;
    }
    Ok(Dimension { exponents })
}

/// The dimensions of the variables `obj`.
pub(crate) fn dimensions(obj: &Bound<'_, PyAny>) -> PyResult<Vec<Dimension>> {
    obj.try_iter()?.map(|x| dimension(&x?)).collect()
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

/// The exponents of the group `obj`, each read through `fractions.Fraction` as the ctypes
/// layer reads it.
pub(crate) fn group(m: &Bound<'_, PyModule>, obj: &Bound<'_, PyAny>) -> PyResult<Vec<Fraction>> {
    let fraction = m.py().import("fractions")?.getattr("Fraction")?;
    let mut out = Vec::new();
    for x in obj.try_iter()? {
        let value = fraction.call1((x?,))?;
        let num = value.getattr("numerator")?.extract::<i64>()?;
        let den = value.getattr("denominator")?.extract::<i64>()?;
        out.push(exact(num, den).map_err(|e| raise(m, &e))?);
    }
    Ok(out)
}
