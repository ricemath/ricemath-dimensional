//! The functions of the source module `forces`.

use pyo3::prelude::*;

crate::scalar::scalars! { forces;
    strouhal strouhal_f32 (f, l, v);
    knudsen knudsen_f32 (lambda_, l);
    weber weber_f32 (rho, v, l, sigma);
    capillary capillary_f32 (mu, v, sigma);
    bond bond_f32 (drho, g, l, sigma);
    archimedes archimedes_f32 (rho, drho, g, l, mu);
    galilei galilei_f32 (g, l, nu);
    morton morton_f32 (g, mu, drho, rho, sigma);
    ohnesorge ohnesorge_f32 (mu, rho, sigma, l);
    dean dean_f32 (rho, v, d, mu, dc);
    rossby rossby_f32 (v, f, l);
    ekman ekman_f32 (nu, f, l);
    cauchy cauchy_f32 (rho, v, k_bulk);
    stokes_number stokes_number_f32 (tau, v, l);
    hartmann hartmann_f32 (b, l, sigma_e, mu);
}
