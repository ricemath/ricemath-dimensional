# Methods of the notation module (src/notation.rs). Written from the code.

The notation is a list of base symbols from M, L, T, I, Θ, N, J, each with an optional `^` and a signed integer exponent, for example `M L^-1 T^-2`. The symbols are the ones named in the SI Brochure; the register marks that work as not read. The text `1` is the dimensionless dimension.

## format_dimension

What it calculates: the text of a dimension. Steps: for each base symbol in the order M, L, T, I, Θ, N, J, skip an exponent of 0; write a single space before every symbol after the first; write the symbol; if the exponent is not 1 write `^`, then `-` for a negative exponent, then the decimal digits of the magnitude. If nothing was written, write `1`. The text goes into the caller's buffer; if it does not fit the function returns `Error::InvalidInput` naming `buf`. It returns the written part as `&str`.

## parse_dimension

What it calculates: the dimension of a text in the notation. Steps: split the text at spaces, `*` and `·` and drop empty tokens; no token is an error. A first token `1` alone gives the dimensionless dimension, `1` with more tokens is an error. For each token split at `^` into a symbol and a signed integer exponent (default 1; a sign `+` or `-` and then ASCII digits only); the symbol `Theta` is read as `Θ`; find the symbol in the base list (unknown is an error) and add the exponent to its slot with a checked add. A repeated symbol adds. An error in the text gives `Error::InvalidInput` naming `text`; an exponent overflow gives `Error::NoValue`.
