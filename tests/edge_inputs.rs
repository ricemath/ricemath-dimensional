//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_dimensional::pi::{
    is_repeating_set, pi_value, prototype_value, repeating_by_preference,
};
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

/// The same number in the smaller float type.
fn narrow(x: f64) -> f32 {
    Float::from_f64(x)
}

#[test]
fn numbers_of_the_plain_functions_1() {
    sweeps! {
        grashof(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5) => grashof::<f64>(g, beta, dt, l, nu);
        grashof_f32(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5) => grashof::<f32>(narrow(g), narrow(beta), narrow(dt), narrow(l), narrow(nu)).map(f64::from);
        rayleigh(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5, alpha = 1.5) => rayleigh::<f64>(g, beta, dt, l, nu, alpha);
        rayleigh_f32(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, nu = 1.5, alpha = 1.5) => rayleigh::<f32>(narrow(g), narrow(beta), narrow(dt), narrow(l), narrow(nu), narrow(alpha)).map(f64::from);
        richardson(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, v = 1.5) => richardson::<f64>(g, beta, dt, l, v);
        richardson_f32(g = 1.5, beta = 1.5, dt = 1.5, l = 1.5, v = 1.5) => richardson::<f32>(narrow(g), narrow(beta), narrow(dt), narrow(l), narrow(v)).map(f64::from);
        eckert(v = 1.5, cp = 1.5, dt = 1.5) => eckert::<f64>(v, cp, dt);
        eckert_f32(v = 1.5, cp = 1.5, dt = 1.5) => eckert::<f32>(narrow(v), narrow(cp), narrow(dt)).map(f64::from);
        reynolds(rho = 1.5, v = 1.5, l = 1.5, mu = 1.5) => reynolds::<f64>(rho, v, l, mu);
        reynolds_f32(rho = 1.5, v = 1.5, l = 1.5, mu = 1.5) => reynolds::<f32>(narrow(rho), narrow(v), narrow(l), narrow(mu)).map(f64::from);
        reynolds_kinematic(v = 1.5, l = 1.5, nu = 1.5) => reynolds_kinematic::<f64>(v, l, nu);
        reynolds_kinematic_f32(v = 1.5, l = 1.5, nu = 1.5) => reynolds_kinematic::<f32>(narrow(v), narrow(l), narrow(nu)).map(f64::from);
        mach(v = 1.5, c = 1.5) => mach::<f64>(v, c);
        mach_f32(v = 1.5, c = 1.5) => mach::<f32>(narrow(v), narrow(c)).map(f64::from);
        froude(v = 1.5, g = 1.5, l = 1.5) => froude::<f64>(v, g, l);
        froude_f32(v = 1.5, g = 1.5, l = 1.5) => froude::<f32>(narrow(v), narrow(g), narrow(l)).map(f64::from);
        euler(dp = 1.5, rho = 1.5, v = 1.5) => euler::<f64>(dp, rho, v);
        euler_f32(dp = 1.5, rho = 1.5, v = 1.5) => euler::<f32>(narrow(dp), narrow(rho), narrow(v)).map(f64::from);
        strouhal(f = 1.5, l = 1.5, v = 1.5) => strouhal::<f64>(f, l, v);
        strouhal_f32(f = 1.5, l = 1.5, v = 1.5) => strouhal::<f32>(narrow(f), narrow(l), narrow(v)).map(f64::from);
        knudsen(lambda = 1.5, l = 1.5) => knudsen::<f64>(lambda, l);
        knudsen_f32(lambda = 1.5, l = 1.5) => knudsen::<f32>(narrow(lambda), narrow(l)).map(f64::from);
        weber(rho = 1.5, v = 1.5, l = 1.5, sigma = 1.5) => weber::<f64>(rho, v, l, sigma);
        weber_f32(rho = 1.5, v = 1.5, l = 1.5, sigma = 1.5) => weber::<f32>(narrow(rho), narrow(v), narrow(l), narrow(sigma)).map(f64::from);
    }
}

#[test]
fn numbers_of_the_plain_functions_2() {
    sweeps! {
        capillary(mu = 1.5, v = 1.5, sigma = 1.5) => capillary::<f64>(mu, v, sigma);
        capillary_f32(mu = 1.5, v = 1.5, sigma = 1.5) => capillary::<f32>(narrow(mu), narrow(v), narrow(sigma)).map(f64::from);
        bond(drho = 1.5, g = 1.5, l = 1.5, sigma = 1.5) => bond::<f64>(drho, g, l, sigma);
        bond_f32(drho = 1.5, g = 1.5, l = 1.5, sigma = 1.5) => bond::<f32>(narrow(drho), narrow(g), narrow(l), narrow(sigma)).map(f64::from);
        archimedes(rho = 1.5, drho = 1.5, g = 1.5, l = 1.5, mu = 1.5) => forces::archimedes::<f64>(rho, drho, g, l, mu);
        archimedes_f32(rho = 1.5, drho = 1.5, g = 1.5, l = 1.5, mu = 1.5) => forces::archimedes::<f32>(narrow(rho), narrow(drho), narrow(g), narrow(l), narrow(mu)).map(f64::from);
        galilei(g = 1.5, l = 1.5, nu = 1.5) => forces::galilei::<f64>(g, l, nu);
        galilei_f32(g = 1.5, l = 1.5, nu = 1.5) => forces::galilei::<f32>(narrow(g), narrow(l), narrow(nu)).map(f64::from);
        morton(g = 1.5, mu = 1.5, drho = 1.5, rho = 1.5, sigma = 1.5) => forces::morton::<f64>(g, mu, drho, rho, sigma);
        morton_f32(g = 1.5, mu = 1.5, drho = 1.5, rho = 1.5, sigma = 1.5) => forces::morton::<f32>(narrow(g), narrow(mu), narrow(drho), narrow(rho), narrow(sigma)).map(f64::from);
        ohnesorge(mu = 1.5, rho = 1.5, sigma = 1.5, l = 1.5) => forces::ohnesorge::<f64>(mu, rho, sigma, l);
        ohnesorge_f32(mu = 1.5, rho = 1.5, sigma = 1.5, l = 1.5) => forces::ohnesorge::<f32>(narrow(mu), narrow(rho), narrow(sigma), narrow(l)).map(f64::from);
        dean(rho = 1.5, v = 1.5, d = 1.5, mu = 1.5, dc = 1.5) => forces::dean::<f64>(rho, v, d, mu, dc);
        dean_f32(rho = 1.5, v = 1.5, d = 1.5, mu = 1.5, dc = 1.5) => forces::dean::<f32>(narrow(rho), narrow(v), narrow(d), narrow(mu), narrow(dc)).map(f64::from);
        rossby(v = 1.5, f = 1.5, l = 1.5) => forces::rossby::<f64>(v, f, l);
        rossby_f32(v = 1.5, f = 1.5, l = 1.5) => forces::rossby::<f32>(narrow(v), narrow(f), narrow(l)).map(f64::from);
        ekman(nu = 1.5, f = 1.5, l = 1.5) => forces::ekman::<f64>(nu, f, l);
        ekman_f32(nu = 1.5, f = 1.5, l = 1.5) => forces::ekman::<f32>(narrow(nu), narrow(f), narrow(l)).map(f64::from);
        cauchy(rho = 1.5, v = 1.5, k_bulk = 1.5) => forces::cauchy::<f64>(rho, v, k_bulk);
        cauchy_f32(rho = 1.5, v = 1.5, k_bulk = 1.5) => forces::cauchy::<f32>(narrow(rho), narrow(v), narrow(k_bulk)).map(f64::from);
        stokes_number(tau = 1.5, v = 1.5, l = 1.5) => forces::stokes_number::<f64>(tau, v, l);
        stokes_number_f32(tau = 1.5, v = 1.5, l = 1.5) => forces::stokes_number::<f32>(narrow(tau), narrow(v), narrow(l)).map(f64::from);
        hartmann(b = 1.5, l = 1.5, sigma_e = 1.5, mu = 1.5) => forces::hartmann::<f64>(b, l, sigma_e, mu);
        hartmann_f32(b = 1.5, l = 1.5, sigma_e = 1.5, mu = 1.5) => forces::hartmann::<f32>(narrow(b), narrow(l), narrow(sigma_e), narrow(mu)).map(f64::from);
    }
}

#[test]
fn numbers_of_the_plain_functions_3() {
    sweeps! {
        prandtl(cp = 1.5, mu = 1.5, k = 1.5) => prandtl::<f64>(cp, mu, k);
        prandtl_f32(cp = 1.5, mu = 1.5, k = 1.5) => prandtl::<f32>(narrow(cp), narrow(mu), narrow(k)).map(f64::from);
        nusselt(h = 1.5, l = 1.5, k = 1.5) => nusselt::<f64>(h, l, k);
        nusselt_f32(h = 1.5, l = 1.5, k = 1.5) => nusselt::<f32>(narrow(h), narrow(l), narrow(k)).map(f64::from);
        biot(h = 1.5, l = 1.5, k = 1.5) => biot::<f64>(h, l, k);
        biot_f32(h = 1.5, l = 1.5, k = 1.5) => biot::<f32>(narrow(h), narrow(l), narrow(k)).map(f64::from);
        peclet(v = 1.5, l = 1.5, alpha = 1.5) => peclet::<f64>(v, l, alpha);
        peclet_f32(v = 1.5, l = 1.5, alpha = 1.5) => peclet::<f32>(narrow(v), narrow(l), narrow(alpha)).map(f64::from);
        stanton(h = 1.5, rho = 1.5, v = 1.5, cp = 1.5) => stanton::<f64>(h, rho, v, cp);
        stanton_f32(h = 1.5, rho = 1.5, v = 1.5, cp = 1.5) => stanton::<f32>(narrow(h), narrow(rho), narrow(v), narrow(cp)).map(f64::from);
        fourier(alpha = 1.5, t = 1.5, l = 1.5) => fourier::<f64>(alpha, t, l);
        fourier_f32(alpha = 1.5, t = 1.5, l = 1.5) => fourier::<f32>(narrow(alpha), narrow(t), narrow(l)).map(f64::from);
        jakob(cp = 1.5, dt = 1.5, h_fg = 1.5) => heat::jakob::<f64>(cp, dt, h_fg);
        jakob_f32(cp = 1.5, dt = 1.5, h_fg = 1.5) => heat::jakob::<f32>(narrow(cp), narrow(dt), narrow(h_fg)).map(f64::from);
        stefan(cp = 1.5, dt = 1.5, l_f = 1.5) => heat::stefan::<f64>(cp, dt, l_f);
        stefan_f32(cp = 1.5, dt = 1.5, l_f = 1.5) => heat::stefan::<f32>(narrow(cp), narrow(dt), narrow(l_f)).map(f64::from);
        graetz(v = 1.5, d = 1.5, x = 1.5, alpha = 1.5) => heat::graetz::<f64>(v, d, x, alpha);
        graetz_f32(v = 1.5, d = 1.5, x = 1.5, alpha = 1.5) => heat::graetz::<f32>(narrow(v), narrow(d), narrow(x), narrow(alpha)).map(f64::from);
        boiling(q = 1.5, mass_flux = 1.5, h_fg = 1.5) => heat::boiling::<f64>(q, mass_flux, h_fg);
        boiling_f32(q = 1.5, mass_flux = 1.5, h_fg = 1.5) => heat::boiling::<f32>(narrow(q), narrow(mass_flux), narrow(h_fg)).map(f64::from);
        schmidt(nu = 1.5, d = 1.5) => schmidt::<f64>(nu, d);
        schmidt_f32(nu = 1.5, d = 1.5) => schmidt::<f32>(narrow(nu), narrow(d)).map(f64::from);
        sherwood(hm = 1.5, l = 1.5, d = 1.5) => sherwood::<f64>(hm, l, d);
        sherwood_f32(hm = 1.5, l = 1.5, d = 1.5) => sherwood::<f32>(narrow(hm), narrow(l), narrow(d)).map(f64::from);
    }
}

#[test]
fn numbers_of_the_plain_functions_4() {
    sweeps! {
        lewis(alpha = 1.5, d = 1.5) => lewis::<f64>(alpha, d);
        lewis_f32(alpha = 1.5, d = 1.5) => lewis::<f32>(narrow(alpha), narrow(d)).map(f64::from);
        mass_peclet(v = 1.5, l = 1.5, d = 1.5) => mass_peclet::<f64>(v, l, d);
        mass_peclet_f32(v = 1.5, l = 1.5, d = 1.5) => mass_peclet::<f32>(narrow(v), narrow(l), narrow(d)).map(f64::from);
        damkohler(k = 1.5, l = 1.5, v = 1.5) => mass::damkohler::<f64>(k, l, v);
        damkohler_f32(k = 1.5, l = 1.5, v = 1.5) => mass::damkohler::<f32>(narrow(k), narrow(l), narrow(v)).map(f64::from);
        thiele_modulus(l = 1.5, k = 1.5, d = 1.5) => mass::thiele_modulus::<f64>(l, k, d);
        thiele_modulus_f32(l = 1.5, k = 1.5, d = 1.5) => mass::thiele_modulus::<f32>(narrow(l), narrow(k), narrow(d)).map(f64::from);
        mass_stanton(hm = 1.5, v = 1.5) => mass::mass_stanton::<f64>(hm, v);
        mass_stanton_f32(hm = 1.5, v = 1.5) => mass::mass_stanton::<f32>(narrow(hm), narrow(v)).map(f64::from);
        mass_biot(hm = 1.5, l = 1.5, d = 1.5) => mass::mass_biot::<f64>(hm, l, d);
        mass_biot_f32(hm = 1.5, l = 1.5, d = 1.5) => mass::mass_biot::<f32>(narrow(hm), narrow(l), narrow(d)).map(f64::from);
    }
}

/// Runs a call that must not panic, whatever it returns.
fn no_panic<R>(name: &str, call: impl FnOnce() -> R) {
    assert!(
        catch_unwind(AssertUnwindSafe(call)).is_ok(),
        "panic in {name}"
    );
}

const WHOLE: [i32; 5] = [0, -1, 1, i32::MIN, i32::MAX];
const WHOLE_LONG: [i64; 5] = [0, -1, 1, i64::MIN, i64::MAX];

fn mixed() -> Vec<Dimension> {
    let mut out = Vec::new();
    for a in WHOLE {
        for b in WHOLE {
            out.push(Dimension::new(a, b, a, b, a, b, a));
        }
    }
    out.push(Dimension::DIMENSIONLESS);
    out.push(Dimension::MASS);
    out
}

#[test]
fn dimension_methods_and_exact_whole_numbers() {
    let all = mixed();
    for &d in &all {
        for k in WHOLE {
            no_panic("Dimension::power", || d.power(k));
        }
        for &e in &all {
            no_panic("Dimension::product", || d.product(e));
            no_panic("Dimension::quotient", || d.quotient(e));
        }
        no_panic("Dimension::is_dimensionless", || d.is_dimensionless());
        let mut buf = [0_u8; 64];
        no_panic("format_dimension", || {
            format_dimension(d, &mut buf).map(str::len)
        });
        for size in [0, 1, 2] {
            no_panic("format_dimension", || {
                format_dimension(d, &mut buf[..size]).map(str::len)
            });
        }
    }
}

#[test]
fn rank_product_dimension_and_nullspace_with_extreme_numbers() {
    let all = mixed();
    for chunk in all.chunks(5) {
        no_panic("rank", || rank(chunk));
        let mut out = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
        no_panic("nullspace_basis", || nullspace_basis(chunk, &mut out));
        no_panic("Echelon::new", || Echelon::new(chunk));
        for e in WHOLE_LONG {
            let powers = vec![e; chunk.len()];
            no_panic("product_dimension", || product_dimension(chunk, &powers));
        }
        let mut positions = [0_usize; MAX_VARIABLES];
        no_panic("default_repeating", || {
            default_repeating(chunk, &mut positions)
        });
    }
}

#[test]
fn text_and_symbols() {
    for text in [
        "",
        " ",
        "-",
        "^",
        "L^",
        "L^-",
        "M^99999999999999999999",
        "L^2147483647",
        "L^-2147483648",
        "M*",
        "*M",
        "M**L",
        "Θ",
        "\u{0}",
        "L^2^3",
        "1",
        "M L",
        "M/L/T",
        "L^+2",
        "LLLLLLLLLLLLLLLLLLLLL",
    ] {
        no_panic("parse_dimension", || parse_dimension(text));
        no_panic("find", || find(text));
    }
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length() {
    let none: [Dimension; 0] = [];
    let vars = [
        Dimension::MASS,
        Dimension::LENGTH,
        Dimension::TIME,
        Dimension::MASS,
    ];
    let long = vec![Dimension::MASS; MAX_VARIABLES + 1];
    let mut small = [[Fraction::ONE; MAX_VARIABLES]; 0];
    let mut big = [[Fraction::ONE; MAX_VARIABLES]; MAX_VARIABLES];
    let mut positions: [usize; 0] = [];
    let mut room = [0_usize; MAX_VARIABLES];
    let mut rows = [[0_i64; MAX_VARIABLES]; 0];
    for set in [&none[..], &vars[..], &long[..]] {
        no_panic("rank", || rank(set));
        no_panic("product_dimension", || product_dimension(set, &[]));
        no_panic("product_dimension", || product_dimension(set, &[1, 2]));
        no_panic("nullspace_basis", || nullspace_basis(set, &mut rows));
        no_panic("default_repeating", || {
            default_repeating(set, &mut positions)
        });
        no_panic("default_repeating", || default_repeating(set, &mut room));
        no_panic("repeating_by_preference", || {
            repeating_by_preference(set, &[], &mut room)
        });
        no_panic("repeating_by_preference", || {
            repeating_by_preference(set, &[9, 9, 9, 9], &mut room)
        });
        no_panic("is_repeating_set", || is_repeating_set(set, &[]));
        no_panic("is_repeating_set", || is_repeating_set(set, &[0, 0, 9]));
        no_panic("pi_groups", || pi_groups(set, &[], &mut small));
        no_panic("pi_groups", || pi_groups(set, &[0, 1, 2], &mut big));
        no_panic("pi_groups", || pi_groups(set, &[7, 7], &mut big));
    }
    let group = [Fraction::ONE, Fraction::from_int(-1)];
    for g in [&group[..], &[][..], &[Fraction::ONE; 40][..]] {
        no_panic("pi_value", || pi_value::<f64>(g, &[]));
        no_panic("pi_value", || pi_value::<f64>(g, &[1.0]));
        no_panic("prototype_value", || prototype_value::<f64>(g, &[], &[], 0));
        no_panic("prototype_value", || {
            prototype_value::<f64>(g, &[1.0, 1.0], &[1.0], usize::MAX)
        });
    }
}

#[test]
fn pi_values_with_special_numbers() {
    let half = Fraction::new(1, 2).unwrap();
    for group in [
        [Fraction::ONE, Fraction::from_int(-1)],
        [half, Fraction::from_int(2)],
    ] {
        for x in SPECIAL {
            for y in SPECIAL {
                run("pi_value", &[x, y], || pi_value(&group, &[x, y]));
                for unknown in 0..3 {
                    run("prototype_value", &[x, y], || {
                        prototype_value(&group, &[x, 2.0], &[y, 3.0], unknown)
                    });
                    run("prototype_value", &[x, y], || {
                        prototype_value(&group, &[2.0, y], &[3.0, x], unknown)
                    });
                }
            }
        }
    }
}

#[test]
fn exact_fractions_with_extreme_whole_numbers() {
    let values = [0_i128, 1, -1, i128::MIN, i128::MAX, i128::from(i64::MAX)];
    for n in values {
        for d in values {
            no_panic("rational_new", || Fraction::new(n, d));
            let Some(a) = Fraction::new(n, d) else {
                continue;
            };
            no_panic("rational_checked_neg", || a.checked_neg());
            for m in values {
                for e in values {
                    let Some(b) = Fraction::new(m, e) else {
                        continue;
                    };
                    no_panic("rational_checked_add", || a.checked_add(b));
                    no_panic("rational_checked_sub", || a.checked_sub(b));
                    no_panic("rational_checked_mul", || a.checked_mul(b));
                    no_panic("rational_checked_div", || a.checked_div(b));
                }
            }
        }
    }
}

#[test]
fn functions_without_a_number_argument() {
    assert_ne!(catalog().len(), 0);
    assert_ne!(VERSION, "");
}

// not here: catalog_len: the length of catalog(), checked in functions_without_a_number_argument
// not here: dimension_power: tested as Dimension::power in dimension_methods_and_exact_whole_numbers
// not here: dimension_product: tested as Dimension::product in dimension_methods_and_exact_whole_numbers
// not here: dimension_quotient: tested as Dimension::quotient in dimension_methods_and_exact_whole_numbers
// not here: echelon_form: tested as Echelon::new in rank_product_dimension_and_nullspace_with_extreme_numbers
// not here: error_kind: maps an integer code to a kind, no float argument and no panic path in the C layer
// not here: error_kind_name: gives a text
// not here: note_text: gives a text
// not here: version: gives a text, checked in functions_without_a_number_argument
