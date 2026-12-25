//! The text form of a dimension: format and parse `M L^-1 T^-2`.
//!
//! Status: implemented. Row `DIMENSION-NOTATION` writes this module and its test file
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

use crate::dimension::{BASE_SYMBOLS, Dimension};
use crate::error::{Error, invalid, too_large};

/// Writes the kind of measurement as short text. Use it to display a dimension without storing a measured value.
///
/// Formats `M^e0 L^e1 T^e2 I^e3 Θ^e4 N^e5 J^e6` in base order.
///
/// Zero exponents are omitted, exponent one is implicit, and the dimensionless
/// dimension is `1`. Every `i32` exponent is valid. `buf` must fit the UTF-8 text.
///
/// # Usage
///
/// Use it to show a [`Dimension`] as text without allocation. To read such text back, call
/// [`parse_dimension`]. Size `buf` for the worst case: `Θ` takes two bytes, and each
/// exponent takes up to 12 bytes with its sign and `^`; 7 symbols and 6 spaces need under 140.
/// Common mistake: a short buffer. The output is a `&str` that borrows `buf`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `buf` when the buffer is too short,
/// or [`Error::NoValue`] if the written bytes cannot be interpreted as UTF-8.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::Dimension;
/// use ricemath_dimensional::notation::format_dimension;
/// let mut buf = [0_u8; 32];
/// assert_eq!(format_dimension(Dimension::AREA, &mut buf), Ok("L^2"));
/// ```
///
/// # See also
///
/// - [`parse_dimension`]: the inverse; it reads this text back.
///
/// # References
/// Method: [docs/methods/notation.md#format_dimension](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/notation.md#format_dimension).
/// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::notation::parse_dimension`] to read this text back into a dimension.
/// Read about [UTF-8](https://en.wikipedia.org/wiki/UTF-8) on Wikipedia.
pub fn format_dimension(d: Dimension, buf: &mut [u8]) -> Result<&str, Error> {
    let mut written = 0;
    for (symbol, exponent) in BASE_SYMBOLS.iter().zip(d.exponents) {
        if exponent == 0 {
            continue;
        }
        if written != 0 {
            append(buf, &mut written, b" ")?;
        }
        append(buf, &mut written, symbol.as_bytes())?;
        if exponent != 1 {
            append(buf, &mut written, b"^")?;
            if exponent < 0 {
                append(buf, &mut written, b"-")?;
            }
            let mut digits = [0_u8; 11];
            let mut magnitude = exponent.unsigned_abs();
            let mut count = 0;
            for digit in digits.iter_mut().rev() {
                *digit = b'0' + u8::try_from(magnitude % 10).map_err(|_| too_large())?;
                magnitude /= 10;
                count += 1;
                if magnitude == 0 {
                    break;
                }
            }
            let text = digits.get(digits.len() - count..).ok_or_else(too_large)?;
            append(buf, &mut written, text)?;
        }
    }
    if written == 0 {
        append(buf, &mut written, b"1")?;
    }
    core::str::from_utf8(buf.get(..written).ok_or_else(too_large)?).map_err(|_| too_large())
}

/// Appends bytes to the caller buffer, checking the remaining capacity.
fn append(buf: &mut [u8], written: &mut usize, text: &[u8]) -> Result<(), Error> {
    let end = written.checked_add(text.len()).ok_or_else(too_large)?;
    let target = buf
        .get_mut(*written..end)
        .ok_or_else(|| invalid("buf", "is too short for the text"))?;
    target.copy_from_slice(text);
    *written = end;
    Ok(())
}

/// Reads a kind of measurement from short text. Use it when a user or file supplies a dimension.
///
/// Parses a dimension by adding the integer exponents of each base symbol.
///
/// Accepts the module grammar: separators space, `*`, and `·`; symbols from
/// [`BASE_SYMBOLS`] or `Theta`; optional `^` followed by a signed ASCII decimal
/// `i32`. The token `1` must occur alone. Repeated symbols add with checked sums.
///
/// # Usage
///
/// Use it to read a dimension from user text or a config value. To write one, call
/// [`format_dimension`]. Symbols are case-sensitive: `M L T I Θ N J` or `Theta`.
/// Exponents are `i32` with an optional sign. Repeated symbols add: `L L` is `L^2`.
/// Common mistakes: `/` for division (write `L^-1`), a lower-case symbol, and `1` mixed
/// with other tokens.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `text` for an empty input or a token
/// outside the grammar (including an exponent outside `i32`). Returns
/// [`Error::NoValue`] if a sum of exponents leaves `i32`.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::Dimension;
/// use ricemath_dimensional::notation::parse_dimension;
/// assert_eq!(parse_dimension("M L^-1 T^-2"), Ok(Dimension::PRESSURE));
/// assert!(parse_dimension("L/T").is_err());
/// ```
///
/// # See also
///
/// - [`format_dimension`]: the inverse; it writes this text.
///
/// # References
/// Method: [docs/methods/notation.md#parse_dimension](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/notation.md#parse_dimension).
/// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::notation::format_dimension`] to write a consistent spelling of the result, then [`crate::matrix::rank`] to compare it with other dimensions.
/// Read about [token](https://en.wikipedia.org/wiki/Lexical_analysis) on Wikipedia.
pub fn parse_dimension(text: &str) -> Result<Dimension, Error> {
    let mut tokens = text
        .split([' ', '*', '·'])
        .filter(|token| !token.is_empty());
    let first = tokens.next().ok_or_else(invalid_text)?;
    if first == "1" {
        return if tokens.next().is_none() {
            Ok(Dimension::DIMENSIONLESS)
        } else {
            Err(invalid_text())
        };
    }
    let mut dimension = Dimension::DIMENSIONLESS;
    for token in core::iter::once(first).chain(tokens) {
        let (symbol, exponent) = match token.split_once('^') {
            Some((symbol, text)) => (symbol, parse_exponent(text)?),
            None => (token, 1),
        };
        let symbol = if symbol == "Theta" { "Θ" } else { symbol };
        let (slot, _) = dimension
            .exponents
            .iter_mut()
            .zip(BASE_SYMBOLS)
            .find(|(_, base)| *base == symbol)
            .ok_or_else(invalid_text)?;
        *slot = slot.checked_add(exponent).ok_or_else(too_large)?;
    }
    Ok(dimension)
}

/// Checks ASCII exponent syntax before parsing the bounded integer.
fn parse_exponent(text: &str) -> Result<i32, Error> {
    let digits = text
        .strip_prefix('+')
        .or_else(|| text.strip_prefix('-'))
        .unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return Err(invalid_text());
    }
    text.parse().map_err(|_| invalid_text())
}

/// Reports a violation of the dimension text grammar.
const fn invalid_text() -> Error {
    invalid("text", "must follow the dimension notation grammar")
}
