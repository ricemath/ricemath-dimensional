//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_dimensional::pi::pi_value;
use ricemath_dimensional::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

impl Random {
    /// A whole number in `-limit..=limit`.
    fn whole(&mut self, limit: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        let span = u32::try_from(2 * limit + 1).unwrap();
        i32::try_from(top % span).unwrap() - limit
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A few operations, each with a rounding error of at most half a unit in the last place.
const FEW_OPERATIONS: f64 = 1.0e-14;

#[test]
fn reynolds_scales_with_speed_and_matches_its_kinematic_form() {
    law(
        13,
        [
            (0.5, 2.0e3),
            (0.01, 50.0),
            (0.01, 5.0),
            (1.0e-5, 1.0),
            (0.5, 4.0),
        ],
        |[rho, v, l, mu, k]| {
            let base = reynolds(rho, v, l, mu).unwrap();
            close(
                "scale",
                reynolds(rho, k * v, l, mu).unwrap(),
                k * base,
                FEW_OPERATIONS,
            );
            close(
                "kinematic",
                reynolds_kinematic(v, l, mu / rho).unwrap(),
                base,
                FEW_OPERATIONS,
            );
        },
    );
}

#[test]
fn rayleigh_is_grashof_times_prandtl() {
    law(
        29,
        [
            (1.0, 20.0),
            (1.0e-4, 1.0e-2),
            (1.0, 80.0),
            (0.1, 5.0),
            (1.0e-6, 1.0e-4),
            (1.0e-7, 1.0e-3),
            (1.0e-6, 1.0e-3),
        ],
        |[g, beta, dt, l, nu, alpha, d]| {
            let ra = rayleigh(g, beta, dt, l, nu, alpha).unwrap();
            let gr = grashof(g, beta, dt, l, nu).unwrap();
            let pr = schmidt(nu, d).unwrap() / lewis(alpha, d).unwrap();
            close("rayleigh", ra, gr * pr, FEW_OPERATIONS);
        },
    );
}

#[test]
fn nusselt_equals_biot_and_sherwood_equals_mass_biot() {
    law(
        31,
        [(0.1, 1.0e3), (0.001, 10.0), (0.01, 400.0)],
        |[h, l, k]| {
            assert_eq!(
                nusselt(h, l, k).unwrap().to_bits(),
                biot(h, l, k).unwrap().to_bits()
            );
            let nu = mass::mass_biot(h, l, k).unwrap();
            assert_eq!(sherwood(h, l, k).unwrap().to_bits(), nu.to_bits());
        },
    );
}

#[test]
fn peclet_is_symmetric_in_speed_and_length_and_scales() {
    law(
        37,
        [(0.01, 50.0), (0.01, 5.0), (1.0e-7, 1.0e-3), (0.5, 4.0)],
        |[v, l, alpha, k]| {
            assert_eq!(
                peclet(v, l, alpha).unwrap().to_bits(),
                peclet(l, v, alpha).unwrap().to_bits()
            );
            close(
                "scale",
                peclet(k * v, l, alpha).unwrap(),
                k * peclet(v, l, alpha).unwrap(),
                FEW_OPERATIONS,
            );
            close(
                "stanton",
                stanton(k, 1.0, v, 1.0).unwrap(),
                k / v,
                FEW_OPERATIONS,
            );
        },
    );
}

#[test]
fn bond_scales_with_the_square_of_the_length() {
    law(
        41,
        [
            (1.0, 1.0e3),
            (1.0, 20.0),
            (1.0e-4, 1.0),
            (0.01, 0.5),
            (0.5, 4.0),
        ],
        |[drho, g, l, sigma, k]| {
            let base = bond(drho, g, l, sigma).unwrap();
            close(
                "bond",
                bond(drho, g, k * l, sigma).unwrap(),
                k * k * base,
                FEW_OPERATIONS,
            );
            let flip = weber(drho, g, l, sigma).unwrap();
            close(
                "weber",
                weber(drho, k * g, l, sigma).unwrap(),
                k * k * flip,
                FEW_OPERATIONS,
            );
        },
    );
}

/// A list of `count` random dimensions with small exponents.
fn dimensions(random: &mut Random, count: usize) -> Vec<Dimension> {
    (0..count)
        .map(|_| {
            let mut e = [0_i32; BASE_COUNT];
            for x in &mut e {
                *x = random.whole(3);
            }
            Dimension { exponents: e }
        })
        .collect()
}

#[test]
fn the_null_space_gives_numbers_without_dimension_and_rank_adds_up() {
    let mut random = Random(43);
    for _ in 0..CASES {
        let count = usize::try_from(random.whole(3) + 4).unwrap();
        let vars = dimensions(&mut random, count);
        let rank = rank(&vars).unwrap();
        let mut rows = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
        let groups = nullspace_basis(&vars, &mut rows).unwrap();
        assert_eq!(groups + rank, vars.len(), "{vars:?}");
        for row in &rows[..groups] {
            let product = product_dimension(&vars, &row[..vars.len()]).unwrap();
            assert!(product.is_dimensionless(), "{vars:?} {row:?}");
        }
    }
}

#[test]
fn the_text_of_a_dimension_parses_back_and_the_product_has_an_inverse() {
    let mut random = Random(47);
    for _ in 0..CASES {
        let pair = dimensions(&mut random, 2);
        let mut buffer = [0_u8; 128];
        let text = format_dimension(pair[0], &mut buffer).unwrap();
        assert_eq!(parse_dimension(text).unwrap(), pair[0], "{text}");
        let product = pair[0].product(pair[1]).unwrap();
        assert_eq!(product.quotient(pair[1]).unwrap(), pair[0]);
        assert_eq!(pair[0].power(2).unwrap(), pair[0].product(pair[0]).unwrap());
    }
}

#[test]
fn a_pi_group_scales_with_its_powers() {
    let group = [Fraction::ONE, Fraction::from_int(-2), Fraction::from_int(3)];
    law(
        53,
        [(0.5, 20.0), (0.5, 20.0), (0.5, 20.0), (0.5, 4.0)],
        |[a, b, c, k]| {
            let base = pi_value(&group, &[a, b, c]).unwrap();
            close(
                "first",
                pi_value(&group, &[k * a, b, c]).unwrap(),
                k * base,
                FEW_OPERATIONS,
            );
            close(
                "second",
                pi_value(&group, &[a, k * b, c]).unwrap(),
                base / (k * k),
                FEW_OPERATIONS,
            );
            close(
                "third",
                pi_value(&group, &[a, b, k * c]).unwrap(),
                base * k * k * k,
                FEW_OPERATIONS,
            );
        },
    );
}

#[test]
fn find_gives_back_each_row_of_the_catalog() {
    // The catalog is a list in a fixed order with unique symbols: find gives each row back.
    for number in catalog() {
        assert_eq!(find(number.symbol).unwrap(), number);
    }
}
