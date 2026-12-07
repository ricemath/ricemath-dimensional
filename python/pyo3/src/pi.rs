//! The value functions of the source module `pi`, in f64 and f32. The slices `values`, `model`
//! and `prototype` are read through the buffer protocol.

use crate::convert::{floats32, floats64, group, index, raise};
use pyo3::prelude::*;
use ricemath_dimensional::pi;

/// `pi_value` in f64; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn pi_value(
    m: &Bound<'_, PyModule>,
    group: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
) -> PyResult<f64> {
    let exponents = crate::convert::group(m, group)?;
    let values = floats64(values)?;
    let result = m.py().detach(|| pi::pi_value(&exponents, &values));
    result.map_err(|e| raise(m, &e))
}

/// `pi_value` in f32; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn pi_value_f32(
    m: &Bound<'_, PyModule>,
    group: &Bound<'_, PyAny>,
    values: &Bound<'_, PyAny>,
) -> PyResult<f32> {
    let exponents = crate::convert::group(m, group)?;
    let values = floats32(values)?;
    let result = m.py().detach(|| pi::pi_value(&exponents, &values));
    result.map_err(|e| raise(m, &e))
}

/// `prototype_value` in f64; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn prototype_value(
    m: &Bound<'_, PyModule>,
    group: &Bound<'_, PyAny>,
    model: &Bound<'_, PyAny>,
    prototype: &Bound<'_, PyAny>,
    unknown: i64,
) -> PyResult<f64> {
    let exponents = crate::convert::group(m, group)?;
    let (model, prototype) = (floats64(model)?, floats64(prototype)?);
    let unknown = index(unknown);
    let result = m
        .py()
        .detach(|| pi::prototype_value(&exponents, &model, &prototype, unknown));
    result.map_err(|e| raise(m, &e))
}

/// `prototype_value` in f32; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn prototype_value_f32(
    m: &Bound<'_, PyModule>,
    group: &Bound<'_, PyAny>,
    model: &Bound<'_, PyAny>,
    prototype: &Bound<'_, PyAny>,
    unknown: i64,
) -> PyResult<f32> {
    let exponents = crate::convert::group(m, group)?;
    let (model, prototype) = (floats32(model)?, floats32(prototype)?);
    let unknown = index(unknown);
    let result = m
        .py()
        .detach(|| pi::prototype_value(&exponents, &model, &prototype, unknown));
    result.map_err(|e| raise(m, &e))
}

/// Adds the functions of this source module to `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(pi_value, m)?)?;
    m.add_function(wrap_pyfunction!(pi_value_f32, m)?)?;
    m.add_function(wrap_pyfunction!(prototype_value, m)?)?;
    m.add_function(wrap_pyfunction!(prototype_value_f32, m)?)?;
    let _ = group;
    Ok(())
}
