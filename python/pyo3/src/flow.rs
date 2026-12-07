//! The functions of the source module `flow`.

use pyo3::prelude::*;

crate::scalar::scalars! { flow;
    reynolds reynolds_f32 (rho, v, l, mu);
    reynolds_kinematic reynolds_kinematic_f32 (v, l, nu);
    mach mach_f32 (v, c);
    froude froude_f32 (v, g, l);
    euler euler_f32 (dp, rho, v);
}
