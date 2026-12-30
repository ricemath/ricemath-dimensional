//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_dimensional::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn numbers_of_flow_heat_mass_and_forces() {
    sweeps! {
        grashof(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5) => grashof::<f64>(g, beta, dt, l, nu);
        grashof_f32(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5) => grashof::<f32>(g as f32, beta as f32, dt as f32, l as f32, nu as f32).map(f64::from);
        rayleigh(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5, alpha = 1.5) => rayleigh::<f64>(g, beta, dt, l, nu, alpha);
        rayleigh_f32(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5, alpha = 1.5) => rayleigh::<f32>(g as f32, beta as f32, dt as f32, l as f32, nu as f32, alpha as f32).map(f64::from);
        richardson(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, v = 1.5) => richardson::<f64>(g, beta, dt, l, v);
        richardson_f32(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, v = 1.5) => richardson::<f32>(g as f32, beta as f32, dt as f32, l as f32, v as f32).map(f64::from);
        eckert(v = 1.5, cp = 1.5, dt = 1.5) => eckert::<f64>(v, cp, dt);
        eckert_f32(v = 1.5, cp = 1.5, dt = 1.5) => eckert::<f32>(v as f32, cp as f32, dt as f32).map(f64::from);
        reynolds(rho = 1.5, v = 1.5, l = 1.5, mu = 1.5) => reynolds::<f64>(rho, v, l, mu);
        reynolds_f32(rho = 1.5, v = 1.5, l = 1.5, mu = 1.5) => reynolds::<f32>(rho as f32, v as f32, l as f32, mu as f32).map(f64::from);
        reynolds_kinematic(v = 1.5, l = 1.5, nu = 1.5) => reynolds_kinematic::<f64>(v, l, nu);
        reynolds_kinematic_f32(v = 1.5, l = 1.5, nu = 1.5) => reynolds_kinematic::<f32>(v as f32, l as f32, nu as f32).map(f64::from);
        mach(v = 1.5, c = 1.5) => mach::<f64>(v, c);
        mach_f32(v = 1.5, c = 1.5) => mach::<f32>(v as f32, c as f32).map(f64::from);
        froude(v = 1.5, g = 1.5, l = 1.5) => froude::<f64>(v, g, l);
        froude_f32(v = 1.5, g = 1.5, l = 1.5) => froude::<f32>(v as f32, g as f32, l as f32).map(f64::from);
        euler(dp = 1.5, rho = 1.5, v = 1.5) => euler::<f64>(dp, rho, v);
        euler_f32(dp = 1.5, rho = 1.5, v = 1.5) => euler::<f32>(dp as f32, rho as f32, v as f32).map(f64::from);
        strouhal(f = 1.5, l = 1.5, v = 1.5) => strouhal::<f64>(f, l, v);
        strouhal_f32(f = 1.5, l = 1.5, v = 1.5) => strouhal::<f32>(f as f32, l as f32, v as f32).map(f64::from);
        knudsen(lambda = 1.5, l = 1.5) => knudsen::<f64>(lambda, l);
        knudsen_f32(lambda = 1.5, l = 1.5) => knudsen::<f32>(lambda as f32, l as f32).map(f64::from);
        weber(rho = 1.5, v = 1.5, l = 1.5, sigma = 1.5) => weber::<f64>(rho, v, l, sigma);
        weber_f32(rho = 1.5, v = 1.5, l = 1.5, sigma = 1.5) => weber::<f32>(rho as f32, v as f32, l as f32, sigma as f32).map(f64::from);
        capillary(mu = 1.5, v = 1.5, sigma = 1.5) => capillary::<f64>(mu, v, sigma);
        capillary_f32(mu = 1.5, v = 1.5, sigma = 1.5) => capillary::<f32>(mu as f32, v as f32, sigma as f32).map(f64::from);
        bond(drho = 1.5, g = 1.5, l = 1.5, sigma = 1.5) => bond::<f64>(drho, g, l, sigma);
        bond_f32(drho = 1.5, g = 1.5, l = 1.5, sigma = 1.5) => bond::<f32>(drho as f32, g as f32, l as f32, sigma as f32).map(f64::from);
        archimedes(rho = 1.5, drho = 1.5, g = 1.5, l = 1.5, mu = 1.5) => archimedes::<f64>(rho, drho, g, l, mu);
        archimedes_f32(rho = 1.5, drho = 1.5, g = 1.5, l = 1.5, mu = 1.5) => archimedes::<f32>(rho as f32, drho as f32, g as f32, l as f32, mu as f32).map(f64::from);
        galilei(g = 1.5, l = 1.5, nu = 1.5) => galilei::<f64>(g, l, nu);
        galilei_f32(g = 1.5, l = 1.5, nu = 1.5) => galilei::<f32>(g as f32, l as f32, nu as f32).map(f64::from);
        morton(g = 1.5, mu = 1.5, drho = 1.5, rho = 1.5, sigma = 1.5) => morton::<f64>(g, mu, drho, rho, sigma);
        morton_f32(g = 1.5, mu = 1.5, drho = 1.5, rho = 1.5, sigma = 1.5) => morton::<f32>(g as f32, mu as f32, drho as f32, rho as f32, sigma as f32).map(f64::from);
        ohnesorge(mu = 1.5, rho = 1.5, sigma = 1.5, l = 1.5) => ohnesorge::<f64>(mu, rho, sigma, l);
        ohnesorge_f32(mu = 1.5, rho = 1.5, sigma = 1.5, l = 1.5) => ohnesorge::<f32>(mu as f32, rho as f32, sigma as f32, l as f32).map(f64::from);
        dean(rho = 1.5, v = 1.5, d = 1.5, mu = 1.5, dc = 1.5) => dean::<f64>(rho, v, d, mu, dc);
        dean_f32(rho = 1.5, v = 1.5, d = 1.5, mu = 1.5, dc = 1.5) => dean::<f32>(rho as f32, v as f32, d as f32, mu as f32, dc as f32).map(f64::from);
        rossby(v = 1.5, f = 1.5, l = 1.5) => rossby::<f64>(v, f, l);
        rossby_f32(v = 1.5, f = 1.5, l = 1.5) => rossby::<f32>(v as f32, f as f32, l as f32).map(f64::from);
        ekman(nu = 1.5, f = 1.5, l = 1.5) => ekman::<f64>(nu, f, l);
        ekman_f32(nu = 1.5, f = 1.5, l = 1.5) => ekman::<f32>(nu as f32, f as f32, l as f32).map(f64::from);
        cauchy(rho = 1.5, v = 1.5, k_bulk = 1.5) => cauchy::<f64>(rho, v, k_bulk);
        cauchy_f32(rho = 1.5, v = 1.5, k_bulk = 1.5) => cauchy::<f32>(rho as f32, v as f32, k_bulk as f32).map(f64::from);
        stokes_number(tau = 1.5, v = 1.5, l = 1.5) => stokes_number::<f64>(tau, v, l);
        stokes_number_f32(tau = 1.5, v = 1.5, l = 1.5) => stokes_number::<f32>(tau as f32, v as f32, l as f32).map(f64::from);
        hartmann(b = 1.5, l = 1.5, sigma_e = 1.5, mu = 1.5) => hartmann::<f64>(b, l, sigma_e, mu);
        hartmann_f32(b = 1.5, l = 1.5, sigma_e = 1.5, mu = 1.5) => hartmann::<f32>(b as f32, l as f32, sigma_e as f32, mu as f32).map(f64::from);
        prandtl(cp = 1.5, mu = 1.5, k = 1.5) => prandtl::<f64>(cp, mu, k);
        prandtl_f32(cp = 1.5, mu = 1.5, k = 1.5) => prandtl::<f32>(cp as f32, mu as f32, k as f32).map(f64::from);
        nusselt(h = 1.5, l = 1.5, k = 1.5) => nusselt::<f64>(h, l, k);
        nusselt_f32(h = 1.5, l = 1.5, k = 1.5) => nusselt::<f32>(h as f32, l as f32, k as f32).map(f64::from);
        biot(h = 1.5, l = 1.5, k = 1.5) => biot::<f64>(h, l, k);
        biot_f32(h = 1.5, l = 1.5, k = 1.5) => biot::<f32>(h as f32, l as f32, k as f32).map(f64::from);
        peclet(v = 1.5, l = 1.5, alpha = 1.5) => peclet::<f64>(v, l, alpha);
        peclet_f32(v = 1.5, l = 1.5, alpha = 1.5) => peclet::<f32>(v as f32, l as f32, alpha as f32).map(f64::from);
        stanton(h = 1.5, rho = 1.5, v = 1.5, cp = 1.5) => stanton::<f64>(h, rho, v, cp);
        stanton_f32(h = 1.5, rho = 1.5, v = 1.5, cp = 1.5) => stanton::<f32>(h as f32, rho as f32, v as f32, cp as f32).map(f64::from);
        fourier(alpha = 1.5, t = 1.5, l = 1.5) => fourier::<f64>(alpha, t, l);
        fourier_f32(alpha = 1.5, t = 1.5, l = 1.5) => fourier::<f32>(alpha as f32, t as f32, l as f32).map(f64::from);
        jakob(cp = 1.5, dt = 1.5, h_fg = 1.5) => jakob::<f64>(cp, dt, h_fg);
        jakob_f32(cp = 1.5, dt = 1.5, h_fg = 1.5) => jakob::<f32>(cp as f32, dt as f32, h_fg as f32).map(f64::from);
        stefan(cp = 1.5, dt = 1.5, l_f = 1.5) => stefan::<f64>(cp, dt, l_f);
        stefan_f32(cp = 1.5, dt = 1.5, l_f = 1.5) => stefan::<f32>(cp as f32, dt as f32, l_f as f32).map(f64::from);
        graetz(v = 1.5, d = 1.5, x = 1.5, alpha = 1.5) => graetz::<f64>(v, d, x, alpha);
        graetz_f32(v = 1.5, d = 1.5, x = 1.5, alpha = 1.5) => graetz::<f32>(v as f32, d as f32, x as f32, alpha as f32).map(f64::from);
        boiling(q = 1.5, mass_flux = 1.5, h_fg = 1.5) => boiling::<f64>(q, mass_flux, h_fg);
        boiling_f32(q = 1.5, mass_flux = 1.5, h_fg = 1.5) => boiling::<f32>(q as f32, mass_flux as f32, h_fg as f32).map(f64::from);
        schmidt(nu = 1.5, d = 1.5) => schmidt::<f64>(nu, d);
        schmidt_f32(nu = 1.5, d = 1.5) => schmidt::<f32>(nu as f32, d as f32).map(f64::from);
        sherwood(hm = 1.5, l = 1.5, d = 1.5) => sherwood::<f64>(hm, l, d);
        sherwood_f32(hm = 1.5, l = 1.5, d = 1.5) => sherwood::<f32>(hm as f32, l as f32, d as f32).map(f64::from);
        lewis(alpha = 1.5, d = 1.5) => lewis::<f64>(alpha, d);
        lewis_f32(alpha = 1.5, d = 1.5) => lewis::<f32>(alpha as f32, d as f32).map(f64::from);
        mass_peclet(v = 1.5, l = 1.5, d = 1.5) => mass_peclet::<f64>(v, l, d);
        mass_peclet_f32(v = 1.5, l = 1.5, d = 1.5) => mass_peclet::<f32>(v as f32, l as f32, d as f32).map(f64::from);
        damkohler(k = 1.5, l = 1.5, v = 1.5) => damkohler::<f64>(k, l, v);
        damkohler_f32(k = 1.5, l = 1.5, v = 1.5) => damkohler::<f32>(k as f32, l as f32, v as f32).map(f64::from);
        thiele_modulus(l = 1.5, k = 1.5, d = 1.5) => thiele_modulus::<f64>(l, k, d);
        thiele_modulus_f32(l = 1.5, k = 1.5, d = 1.5) => thiele_modulus::<f32>(l as f32, k as f32, d as f32).map(f64::from);
        mass_stanton(hm = 1.5, v = 1.5) => mass_stanton::<f64>(hm, v);
        mass_stanton_f32(hm = 1.5, v = 1.5) => mass_stanton::<f32>(hm as f32, v as f32).map(f64::from);
        mass_biot(hm = 1.5, l = 1.5, d = 1.5) => mass_biot::<f64>(hm, l, d);
        mass_biot_f32(hm = 1.5, l = 1.5, d = 1.5) => mass_biot::<f32>(hm as f32, l as f32, d as f32).map(f64::from);
    }
}
