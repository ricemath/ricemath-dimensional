# Methods of the flow module (src/flow.rs). Written from the code.

## reynolds

What it calculates: the dimensionless number `reynolds`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `rho v l / mu`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `mu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::ratio` with the numerator factors `[rho, v, l]` and the denominator factors `[mu]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## reynolds_kinematic

What it calculates: the dimensionless number `reynolds_kinematic`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v l / nu`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `nu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[v, l]` and the denominator factors `[nu]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## mach

What it calculates: the dimensionless number `mach`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v / c`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `c`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Call `scaled::ratio` with the numerator factors `[v]` and the denominator factors `[c]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
4. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## froude

What it calculates: the dimensionless number `froude`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `sqrt(v^2 / (g l))`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::sqrt_ratio` with the numerator factors `[v, v]` and the denominator factors `[g, l]`. It forms the scaled mantissa and exponent as `ratio` does. If the exponent is odd it doubles the mantissa and lowers the exponent by 1, then takes the square root of the mantissa and halves the exponent.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## euler

What it calculates: the dimensionless number `euler`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `dp / (rho v^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `dp`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `v`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[dp]` and the denominator factors `[rho, v, v]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.
