//! The text form of a dimension: format and parse `M L^-1 T^-2`.
//!
//! Status: planned. Row `DIMENSION-NOTATION` writes this module and its test file
//! `tests/notation.rs`, and sets `status: implemented` in `spec/notation.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the grammar, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn format_dimension(d: Dimension, buf: &mut [u8]) -> Result<&str, Error>
//! pub fn parse_dimension(text: &str) -> Result<Dimension, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/notation.yaml` | `format_dimension`, `parse_dimension` | `exact.tsv format_dimension`, `parse_dimension` |
//!
//! `format_dimension`: the symbols of `crate::dimension::BASE_SYMBOLS` (`M L T I Θ N J`, `Θ` is
//! U+0398, two bytes in UTF-8) in this order, only those with an exponent other than 0, joined
//! by one space (U+0020). Exponent 1: the symbol alone; any other exponent: the symbol, `^` and
//! the decimal exponent with `-` for a negative value and no `+` (for example `L^-1`,
//! `M^-2147483648`). The dimensionless dimension is `1`. The text is written to the start of
//! `buf` and the function returns it as `&str` (no allocation; use `core::str::from_utf8` on
//! the written part, and map its error to `Error::NoValue`). Input rule: the text fits in
//! `buf` (name `buf`, "is too short for the text"); every `i32` exponent is valid.
//!
//! `parse_dimension`: the grammar (design point G7 of `PLAN.md`):
//!
//! ```text
//! 1. Separators are ' ' (U+0020), '*' and '·' (U+00B7); a run of separators is one separator;
//!    separators at the start and at the end are ignored. The parts between them are tokens.
//! 2. No token: InvalidInput "text". The text "1" alone (one token) is DIMENSIONLESS; a token
//!    "1" together with other tokens is InvalidInput "text".
//! 3. A token is SYMBOL or SYMBOL^EXPONENT. SYMBOL is one of M, L, T, I, Θ, N, J, or the
//!    alias "Theta" for Θ (case-sensitive). EXPONENT is an optional '+' or '-' and one or more
//!    ASCII digits (leading zeros allowed), with a value in i32; else InvalidInput "text".
//!    A token without '^' has the exponent 1.
//! 4. The exponents of the tokens of one symbol add (checked i32 addition): "L L L" is L^3,
//!    "I^-1 I" is 1. A sum that leaves i32 is Error::NoValue.
//! ```
//!
//! Anything else (a tab, '/', '.', a letter that is not a symbol, a non-ASCII digit) is
//! `Error::InvalidInput` with the name `text`. `parse_dimension(format_dimension(d))` is `d`
//! for every `d`.
