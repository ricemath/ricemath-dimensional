//! The functions of the source module `heat`.

use pyo3::prelude::*;

crate::scalar::scalars! { heat;
    prandtl prandtl_f32 (cp, mu, k);
    nusselt nusselt_f32 (h, l, k);
    biot biot_f32 (h, l, k);
    peclet peclet_f32 (v, l, alpha);
    stanton stanton_f32 (h, rho, v, cp);
    fourier fourier_f32 (alpha, t, l);
    jakob jakob_f32 (cp, dt, h_fg);
    stefan stefan_f32 (cp, dt, l_f);
    graetz graetz_f32 (v, d, x, alpha);
    boiling boiling_f32 (q, mass_flux, h_fg);
}
