//! The functions of the source module `notation`: `format_dimension` and `parse_dimension`.

use crate::convert::{capacity, dimension, raise};
use pyo3::prelude::*;
use ricemath_dimensional::notation;

/// `format_dimension` of `d` into a buffer of `buf` bytes; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn format_dimension(
    m: &Bound<'_, PyModule>,
    d: &Bound<'_, PyAny>,
    buf: i64,
) -> PyResult<String> {
    let size = capacity(buf)?;
    let d = dimension(d)?;
    let result = m.py().detach(|| {
        let mut bytes = vec![0_u8; size];
        notation::format_dimension(d, &mut bytes).map(str::to_owned)
    });
    result.map_err(|e| raise(m, &e))
}

/// `parse_dimension` of `text`; the GIL is released for the math.
#[pyfunction]
#[pyo3(pass_module)]
pub(crate) fn parse_dimension(m: &Bound<'_, PyModule>, text: &str) -> PyResult<Vec<i32>> {
    let result = m.py().detach(|| notation::parse_dimension(text));
    result
        .map(|d| d.exponents.to_vec())
        .map_err(|e| raise(m, &e))
}

/// Adds the functions of this source module to `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(format_dimension, m)?)?;
    m.add_function(wrap_pyfunction!(parse_dimension, m)?)?;
    Ok(())
}
