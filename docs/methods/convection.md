# Methods of the convection module (src/convection.rs). Written from the code.

## grashof

What it calculates: the dimensionless number `grashof`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `g beta dt l^3 / (nu^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `beta`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `dt`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Check `nu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
6. Call `scaled::ratio` with the numerator factors `[g, beta, dt, l, l, l]` and the denominator factors `[nu, nu]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
7. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## rayleigh

What it calculates: the dimensionless number `rayleigh`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `g beta dt l^3 / (nu alpha)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `beta`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `dt`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Check `nu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
6. Check `alpha`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
7. Call `scaled::ratio` with the numerator factors `[g, beta, dt, l, l, l]` and the denominator factors `[nu, alpha]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
8. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## richardson

What it calculates: the dimensionless number `richardson`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `g beta dt l / (v^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `beta`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `dt`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Check `v`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
6. Call `scaled::ratio` with the numerator factors `[g, beta, dt, l]` and the denominator factors `[v, v]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
7. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## eckert

What it calculates: the dimensionless number `eckert`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v^2 / (cp dt)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `cp`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `dt`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[v, v]` and the denominator factors `[cp, dt]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.
