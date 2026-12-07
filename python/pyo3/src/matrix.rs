//! The functions of the source module `matrix`: `rank` and `product_dimension`.

use crate::convert::{dimensions, integers, raise};
use pyo3::prelude::*;
use ricemath_dimensional::matrix;

/// `rank` of the variables `vars_`; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn rank(m: &Bound<'_, PyModule>, vars_: &Bound<'_, PyAny>) -> PyResult<usize> {
    let vars = dimensions(vars_)?;
    let result = m.py().detach(|| matrix::rank(&vars));
    result.map_err(|e| raise(m, &e))
}

/// `product_dimension` of the variables `vars_` and the integer `exponents` (a buffer or a
/// sequence); the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn product_dimension(
    m: &Bound<'_, PyModule>,
    vars_: &Bound<'_, PyAny>,
    exponents: &Bound<'_, PyAny>,
) -> PyResult<Vec<i32>> {
    let vars = dimensions(vars_)?;
    let exponents = integers(exponents)?;
    let result = m
        .py()
        .detach(|| matrix::product_dimension(&vars, &exponents));
    result
        .map(|d| d.exponents.to_vec())
        .map_err(|e| raise(m, &e))
}

/// Adds the functions of this source module to `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(rank, m)?)?;
    m.add_function(wrap_pyfunction!(product_dimension, m)?)?;
    Ok(())
}
