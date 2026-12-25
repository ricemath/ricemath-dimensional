//! The pyo3 module `pyrmathdimensional._native_pyo3`: the exception classes of `pyrmathdimensional`
//! the map from an error of `ricemath-dimensional` to one of them, and the public functions of
//! the ctypes package, one Rust file for each source module of the core crate.
#![forbid(unsafe_code)]

mod convection;
mod convert;
mod errors;
mod flow;
mod forces;
mod heat;
#[rustfmt::skip]
mod keep;
mod mass;
mod matrix;
mod notation;
mod pi;
mod scalar;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_dimensional::Error;

/// The module name of the classes.
const MODULE: &str = "pyrmathdimensional._native_pyo3";

/// Gives the class named `name` of the module `m`.
fn class<'py>(m: &Bound<'py, PyModule>, name: &str) -> PyResult<Bound<'py, PyType>> {
    Ok(m.getattr(name)?.cast_into::<PyType>()?)
}

/// Makes the classes of [`errors::CLASSES`] with `type(name, bases, namespace)` and adds them,
/// the dictionary `ERRORS` and the dictionary `STATUS` (class name to status number) to `m`.
fn add_classes(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let all = PyDict::new(py);
    let status = PyDict::new(py);
    for spec in errors::CLASSES {
        let mut bases = Vec::with_capacity(spec.bases.len());
        for base in spec.bases {
            bases.push(match m.getattr(*base) {
                Ok(own) => own,
                Err(_) => builtins.getattr(*base)?,
            });
        }
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", MODULE)?;
        let made =
            builtins
                .getattr("type")?
                .call1((spec.name, PyTuple::new(py, bases)?, namespace))?;
        m.add(spec.name, &made)?;
        all.set_item(spec.name, made)?;
        status.set_item(spec.name, spec.status)?;
    }
    m.add("ERRORS", all)?;
    m.add("STATUS", status)?;
    m.add("FIELDS", errors::FIELDS.to_vec())?;
    m.add("OPTIONAL_FIELDS", errors::OPTIONAL_FIELDS.to_vec())?;
    Ok(())
}

/// The one mapping function: the exception of the core error `e`, of the class and with the
/// message and fields that the ctypes layer gives for the C status of `e`.
fn to_py_err(m: &Bound<'_, PyModule>, e: &Error) -> PyResult<PyErr> {
    let raised = errors::raised(e);
    let cls = class(m, raised.class.name)?;
    let value = cls.call1((raised.message(),))?;
    value.setattr("status", raised.class.status)?;
    value.setattr("kind", raised.class.status)?;
    value.setattr("kind_name", raised.kind_name())?;
    value.setattr("name", raised.field)?;
    value.setattr("reason", raised.reason)?;
    value.setattr("position", m.py().None())?;
    Ok(PyErr::from_value(value))
}

/// Raises the exception of a sample core error of the status `kind` (1 invalid input of the
/// argument `x`, 2 no value), so a test sees the mapping from Python.
#[pyfunction(name = "_raise_sample")]
#[pyo3(pass_module)]
fn raise_sample(m: &Bound<'_, PyModule>, kind: u8) -> PyResult<()> {
    let e = match kind {
        1 => Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        },
        2 => Error::NoValue {
            reason: "the result is not a finite value of the type",
        },
        _ => return Err(PyValueError::new_err("kind must be 1 or 2")),
    };
    Err(to_py_err(m, &e)?)
}

/// The module `pyrmathdimensional._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_classes(m)?;
    m.add_function(wrap_pyfunction!(raise_sample, m)?)?;
    flow::register(m)?;
    forces::register(m)?;
    convection::register(m)?;
    heat::register(m)?;
    mass::register(m)?;
    pi::register(m)?;
    matrix::register(m)?;
    notation::register(m)?;
    Ok(())
}
