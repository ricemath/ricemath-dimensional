//! The functions of the source module `mass`.

use pyo3::prelude::*;

crate::scalar::scalars! { mass;
    schmidt schmidt_f32 (nu, d);
    sherwood sherwood_f32 (hm, l, d);
    lewis lewis_f32 (alpha, d);
    mass_peclet mass_peclet_f32 (v, l, d);
    damkohler damkohler_f32 (k, l, v);
    thiele_modulus thiele_modulus_f32 (l, k, d);
    mass_stanton mass_stanton_f32 (hm, v);
    mass_biot mass_biot_f32 (hm, l, d);
}
