//! The functions of the source module `convection`.

use pyo3::prelude::*;

crate::scalar::scalars! { convection;
    grashof grashof_f32 (g, beta, dt, l, nu);
    rayleigh rayleigh_f32 (g, beta, dt, l, nu, alpha);
    richardson richardson_f32 (g, beta, dt, l, v);
    eckert eckert_f32 (v, cp, dt);
}
