//! The exception classes of `pyrmathdimensional` and the map from a core error to one of them.
//!
//! The table below has the names, bases, fields and status numbers of
//! `python/pyrmathdimensional/_errors.py`. This module does not use pyo3, so the tests include it.

use ricemath_dimensional::Error;

/// One exception class: its name, its base classes and its status number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClassSpec {
    /// The class name.
    pub(crate) name: &'static str,
    /// The base classes, in order. `Exception` and the built-in bases are Python built-ins.
    pub(crate) bases: &'static [&'static str],
    /// The status number (the low byte of a C status) that raises this class.
    pub(crate) status: u8,
}

/// The classes, in the order of their status numbers 0 to 5.
pub(crate) const CLASSES: [ClassSpec; 6] = [
    ClassSpec {
        name: "DimensionalError",
        bases: &["Exception"],
        status: 0,
    },
    ClassSpec {
        name: "InvalidInputError",
        bases: &["DimensionalError", "ValueError"],
        status: 1,
    },
    ClassSpec {
        name: "NoValueError",
        bases: &["DimensionalError", "ArithmeticError"],
        status: 2,
    },
    ClassSpec {
        name: "NullPointerError",
        bases: &["DimensionalError"],
        status: 3,
    },
    ClassSpec {
        name: "PanicError",
        bases: &["DimensionalError"],
        status: 4,
    },
    ClassSpec {
        name: "UnknownError",
        bases: &["DimensionalError"],
        status: 5,
    },
];

/// The fields that every instance has.
pub(crate) const FIELDS: [&str; 6] = ["status", "kind", "kind_name", "name", "reason", "position"];

/// The fields that an instance has only when the C detail sets them.
pub(crate) const OPTIONAL_FIELDS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The kind names of the status numbers 0 to 5, as `rm_dimensional_error_kind_name` gives them.
pub(crate) const KIND_NAMES: [&str; 6] = [
    "ok",
    "invalid_input",
    "no_value",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// What the mapping function raises for one core error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Raised {
    /// The class that is raised.
    pub(crate) class: ClassSpec,
    /// The field: the argument name of an invalid input, else empty.
    pub(crate) field: &'static str,
    /// The reason text of the core error.
    pub(crate) reason: &'static str,
}

impl Raised {
    /// The kind name of the status of the class.
    pub(crate) fn kind_name(&self) -> &'static str {
        KIND_NAMES
            .get(usize::from(self.class.status))
            .copied()
            .unwrap_or("unknown")
    }

    /// The exception message, in the form of the ctypes layer: `kind_name: field: reason`.
    pub(crate) fn message(&self) -> String {
        format!("{}: {}: {}", self.kind_name(), self.field, self.reason)
    }
}

/// The one mapping function: the class, field and reason that the ctypes layer gives for the C
/// status of the core error `e`.
pub(crate) fn raised(e: &Error) -> Raised {
    let (status, field, reason) = match e {
        Error::InvalidInput { name, reason } => (1, *name, *reason),
        Error::NoValue { reason } => (2, "", *reason),
        _ => (5, "", ""),
    };
    let class = CLASSES.get(status).copied().unwrap_or(CLASSES[5]);
    Raised {
        class,
        field,
        reason,
    }
}
