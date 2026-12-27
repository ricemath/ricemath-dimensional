//! Checks of the derivations in docs/methods: the starting equation `D k = 0` and the repeating-set rules.

use ricemath_dimensional::matrix::{MAX_VARIABLES, product_dimension, rank};
use ricemath_dimensional::nullspace::nullspace_basis;
use ricemath_dimensional::pi::{default_repeating, is_repeating_set, repeating_by_preference};
use ricemath_dimensional::{Dimension, Echelon};

fn vars() -> [Dimension; 4] {
    [
        Dimension::FORCE,
        Dimension::DENSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
    ]
}

#[test]
fn nullspace_vectors_solve_d_k_equals_zero() {
    let v = vars();
    let mut out = [[0_i64; MAX_VARIABLES]; 4];
    let count = nullspace_basis(&v, &mut out).unwrap();
    assert_eq!(count, v.len() - rank(&v).unwrap());
    for row in out.iter().take(count) {
        let k = row.get(..v.len()).unwrap();
        assert_eq!(product_dimension(&v, k).unwrap(), Dimension::DIMENSIONLESS);
        assert!(k.iter().any(|&x| x != 0));
    }
}

#[test]
fn echelon_rank_and_pivots() {
    let v = vars();
    let form = Echelon::new(&v).unwrap();
    assert_eq!(form.rank(), 3);
    assert_eq!(form.pivots(), &[0, 1, 2]);
}

#[test]
fn repeating_choice_is_greedy_and_valid() {
    let v = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
    let mut out = [0; 3];
    assert_eq!(default_repeating(&v, &mut out), Ok(2));
    assert_eq!(&out[..2], &[0, 2]);
    assert_eq!(is_repeating_set(&v, &[0, 2]), Ok(true));
    assert_eq!(repeating_by_preference(&v, &[1, 0, 2], &mut out), Ok(2));
    assert_eq!(&out[..2], &[1, 2]);
    assert_eq!(is_repeating_set(&v, &[1, 2]), Ok(true));
    assert_eq!(is_repeating_set(&v, &[0, 1]), Ok(false));
    assert_eq!(is_repeating_set(&v, &[0]), Ok(false));
}
