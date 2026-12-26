//! A fraction of this library is the shared `num_core::Fraction`, with the limits of this library.

use num_core::Fraction as CoreFraction;
use ricemath_dimensional::pi::{pi_groups, pi_value};
use ricemath_dimensional::{Dimension, Echelon, Error, MAX_VARIABLES};

/// A function of another exact library: it takes the shared type.
fn from_other_library(f: CoreFraction) -> (i128, i128) {
    (f.numer(), f.denom())
}

#[test]
fn a_group_exponent_is_accepted_as_the_shared_type() {
    // Given pi groups, when one exponent goes to a function that takes `num_core::Fraction`,
    // then it builds with no conversion.
    let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
    let mut out = [[CoreFraction::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
    assert_eq!(pi_groups(&vars, &[0, 2], &mut out), Ok(1));
    assert_eq!(from_other_library(out[0][0]), (-1, 2));
    assert_eq!(from_other_library(out[0][1]), (1, 1));
    let form = Echelon::new(&vars).unwrap();
    assert_eq!(from_other_library(form.entry(0, 1)), (1, 2));
}

#[test]
fn the_i64_limit_and_the_divisor_rule_stay() {
    // Given exponents outside the limit of this library, when a function reads them,
    // then the error is the same as before.
    let bad = |r: Result<f64, Error>| {
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "group", .. })),
            "{r:?}"
        );
    };
    bad(pi_value(&[CoreFraction::new(1, 3).unwrap()], &[2.0]));
    bad(pi_value(
        &[CoreFraction::from_int(i128::from(i64::MAX))],
        &[2.0],
    ));
    bad(pi_value(
        &[CoreFraction::from_int(i128::from(i64::MIN))],
        &[2.0],
    ));
    bad(pi_value(&[CoreFraction::from_int(i128::MAX)], &[2.0]));
    // A half exponent in range still works.
    let half = CoreFraction::new(1, 2).unwrap();
    assert_eq!(pi_value(&[half], &[4.0_f64]), Ok(2.0));
    assert_eq!(CoreFraction::new(1, 0), None);
}

#[test]
fn display_is_p_or_p_over_q() {
    assert_eq!(CoreFraction::new(-6, 4).unwrap().to_string(), "-3/2");
    assert_eq!(CoreFraction::new(8, 2).unwrap().to_string(), "4");
}

#[test]
fn rational_is_a_deprecated_alias() {
    // Given user code that names `Rational`, when it builds, then it builds with a warning.
    #[expect(deprecated, reason = "this test checks that the old name still builds")]
    let old: ricemath_dimensional::Rational = CoreFraction::ONE;
    assert_eq!(old, CoreFraction::ONE);
}

#[test]
fn a_changed_byte_in_a_copy_of_the_vendor_folder_fails_and_names_the_file() {
    // Given a changed byte in a copy of the vendor folder, when the checker reads it,
    // then it fails and names the file.
    use std::process::Command;
    let copy = std::path::Path::new("target/core_fraction_copy");
    let _ = std::fs::remove_dir_all(copy);
    std::fs::create_dir_all(copy.join("src")).unwrap();
    let source = std::path::Path::new("vendor/generated/num-core");
    for name in std::fs::read_to_string(source.join("SNAPSHOT"))
        .unwrap()
        .lines()
        .filter_map(|l| l.strip_prefix("file "))
        .filter_map(|l| l.split_once(' ').map(|(_, name)| name))
    {
        std::fs::copy(source.join(name), copy.join(name)).unwrap();
    }
    std::fs::copy(source.join("SNAPSHOT"), copy.join("SNAPSHOT")).unwrap();
    let run = || {
        Command::new("python3")
            .args(["-I", "tools/check_core_snapshot.py"])
            .arg(copy)
            .output()
            .unwrap()
    };
    assert!(run().status.success());
    let file = copy.join("src/fraction.rs");
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.push(b' ');
    std::fs::write(&file, bytes).unwrap();
    let out = run();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("src/fraction.rs"));
    std::fs::remove_dir_all(copy).unwrap();
}
