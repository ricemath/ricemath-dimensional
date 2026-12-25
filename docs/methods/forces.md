# Methods of the forces module (src/forces.rs). Written from the code.

## strouhal

What it calculates: the dimensionless number `strouhal`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `f l / v`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `f`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `v`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[f, l]` and the denominator factors `[v]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## knudsen

What it calculates: the dimensionless number `knudsen`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `lambda / l`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `lambda`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Call `scaled::ratio` with the numerator factors `[lambda]` and the denominator factors `[l]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
4. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## weber

What it calculates: the dimensionless number `weber`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `rho v^2 l / sigma`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `sigma`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::ratio` with the numerator factors `[rho, v, v, l]` and the denominator factors `[sigma]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## capillary

What it calculates: the dimensionless number `capillary`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `mu v / sigma`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `mu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `sigma`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[mu, v]` and the denominator factors `[sigma]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## bond

What it calculates: the dimensionless number `bond`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `drho g l^2 / sigma`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `drho`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `sigma`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::ratio` with the numerator factors `[drho, g, l, l]` and the denominator factors `[sigma]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## archimedes

What it calculates: the dimensionless number `archimedes`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `rho drho g l^3 / (mu^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `drho`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Check `mu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
6. Call `scaled::ratio` with the numerator factors `[rho, drho, g, l, l, l]` and the denominator factors `[mu, mu]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
7. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## galilei

What it calculates: the dimensionless number `galilei`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `g l^3 / (nu^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `nu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[g, l, l, l]` and the denominator factors `[nu, nu]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## morton

What it calculates: the dimensionless number `morton`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `g mu^4 drho / (rho^2 sigma^3)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `g`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `mu`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `drho`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Check `sigma`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
6. Call `scaled::ratio` with the numerator factors `[g, mu, mu, mu, mu, drho]` and the denominator factors `[rho, rho, sigma, sigma, sigma]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
7. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## ohnesorge

What it calculates: the dimensionless number `ohnesorge`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `sqrt(mu^2 / (rho sigma l))`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `mu`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `sigma`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::sqrt_ratio` with the numerator factors `[mu, mu]` and the denominator factors `[rho, sigma, l]`. It forms the scaled mantissa and exponent as `ratio` does. If the exponent is odd it doubles the mantissa and lowers the exponent by 1, then takes the square root of the mantissa and halves the exponent.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## dean

What it calculates: the dimensionless number `dean`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `sqrt(rho^2 v^2 d^3 / (mu^2 dc))`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `mu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Check `dc`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
6. Call `scaled::sqrt_ratio` with the numerator factors `[rho, rho, v, v, d, d, d]` and the denominator factors `[mu, mu, dc]`. It forms the scaled mantissa and exponent as `ratio` does. If the exponent is odd it doubles the mantissa and lowers the exponent by 1, then takes the square root of the mantissa and halves the exponent.
7. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## rossby

What it calculates: the dimensionless number `rossby`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v / (f l)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `f`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[v]` and the denominator factors `[f, l]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## ekman

What it calculates: the dimensionless number `ekman`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `nu / (f l^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `nu`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `f`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[nu]` and the denominator factors `[f, l, l]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## cauchy

What it calculates: the dimensionless number `cauchy`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `rho v^2 / k_bulk`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `k_bulk`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[rho, v, v]` and the denominator factors `[k_bulk]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## stokes_number

What it calculates: the dimensionless number `stokes_number`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `tau v / l`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `tau`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[tau, v]` and the denominator factors `[l]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## hartmann

What it calculates: the dimensionless number `hartmann`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `sqrt(b^2 l^2 sigma_e / mu)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `b`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `sigma_e`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `mu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::sqrt_ratio` with the numerator factors `[b, b, l, l, sigma_e]` and the denominator factors `[mu]`. It forms the scaled mantissa and exponent as `ratio` does. If the exponent is odd it doubles the mantissa and lowers the exponent by 1, then takes the square root of the mantissa and halves the exponent.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.
