//! The macro that makes the f64 and f32 forms of the scalar functions of one source module.

/// Makes, for each `name name_f32 (params)`, the pyfunctions `name` (f64) and `name_f32` (f32)
/// over `ricemath_dimensional::<module>::name`, and the function `register` that adds them.
macro_rules! scalars {
    ($module:ident; $($name:ident $name32:ident ($($p:ident),+);)+) => {
        $(
            #[doc = concat!("`", stringify!($name), "` in f64; the GIL is released for the math.")]
            #[pyfunction]
            #[pyo3(pass_module)]
            pub(crate) fn $name(m: &Bound<'_, PyModule>, $($p: f64),+) -> PyResult<f64> {
                let result =
                    m.py().detach(|| ricemath_dimensional::$module::$name::<f64>($($p),+));
                result.map_err(|e| crate::convert::raise(m, &e))
            }

            #[doc = concat!("`", stringify!($name), "` in f32; the GIL is released for the math.")]
            #[pyfunction]
            #[pyo3(pass_module)]
            pub(crate) fn $name32(m: &Bound<'_, PyModule>, $($p: f32),+) -> PyResult<f32> {
                let result =
                    m.py().detach(|| ricemath_dimensional::$module::$name::<f32>($($p),+));
                result.map_err(|e| crate::convert::raise(m, &e))
            }
        )+

        /// Adds the functions of this source module to `m`.
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($name, m)?)?;
                m.add_function(wrap_pyfunction!($name32, m)?)?;
            )+
            Ok(())
        }
    };
}

pub(crate) use scalars;
