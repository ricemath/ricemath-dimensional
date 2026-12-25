# Methods of the mass module (src/mass.rs). Written from the code.

## schmidt

What it calculates: the dimensionless number `schmidt`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `nu / d`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `nu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Call `scaled::ratio` with the numerator factors `[nu]` and the denominator factors `[d]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
4. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## sherwood

What it calculates: the dimensionless number `sherwood`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `hm l / d`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `hm`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[hm, l]` and the denominator factors `[d]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## lewis

What it calculates: the dimensionless number `lewis`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `alpha / d`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `alpha`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Call `scaled::ratio` with the numerator factors `[alpha]` and the denominator factors `[d]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
4. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## mass_peclet

What it calculates: the dimensionless number `mass_peclet`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v l / d`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[v, l]` and the denominator factors `[d]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## damkohler

What it calculates: the dimensionless number `damkohler`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `k l / v`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `k`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `v`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[k, l]` and the denominator factors `[v]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## thiele_modulus

What it calculates: the dimensionless number `thiele_modulus`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `sqrt(l^2 k / d)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `l`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `k`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::sqrt_ratio` with the numerator factors `[l, l, k]` and the denominator factors `[d]`. It forms the scaled mantissa and exponent as `ratio` does. If the exponent is odd it doubles the mantissa and lowers the exponent by 1, then takes the square root of the mantissa and halves the exponent.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## mass_stanton

What it calculates: the dimensionless number `mass_stanton`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `hm / v`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `hm`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `v`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Call `scaled::ratio` with the numerator factors `[hm]` and the denominator factors `[v]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
4. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## mass_biot

What it calculates: the dimensionless number `mass_biot`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `hm l / d`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `hm`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[hm, l]` and the denominator factors `[d]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.
