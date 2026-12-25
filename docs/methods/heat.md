# Methods of the heat module (src/heat.rs). Written from the code.

## prandtl

What it calculates: the dimensionless number `prandtl`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `cp mu / k`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `cp`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `mu`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `k`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[cp, mu]` and the denominator factors `[k]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## nusselt

What it calculates: the dimensionless number `nusselt`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `h l / k`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `h`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `k`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[h, l]` and the denominator factors `[k]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## biot

What it calculates: the dimensionless number `biot`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `h l / k`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `h`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `k`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[h, l]` and the denominator factors `[k]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## peclet

What it calculates: the dimensionless number `peclet`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v l / alpha`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `alpha`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[v, l]` and the denominator factors `[alpha]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## stanton

What it calculates: the dimensionless number `stanton`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `h / (rho v cp)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `h`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `rho`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `v`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `cp`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::ratio` with the numerator factors `[h]` and the denominator factors `[rho, v, cp]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## fourier

What it calculates: the dimensionless number `fourier`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `alpha t / (l^2)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `alpha`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `t`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[alpha, t]` and the denominator factors `[l, l]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## jakob

What it calculates: the dimensionless number `jakob`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `cp dt / h_fg`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `cp`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `dt`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `h_fg`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[cp, dt]` and the denominator factors `[h_fg]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## stefan

What it calculates: the dimensionless number `stefan`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `cp dt / l_f`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `cp`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `dt`: finite, any sign. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `l_f`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[cp, dt]` and the denominator factors `[l_f]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## graetz

What it calculates: the dimensionless number `graetz`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `v d^2 / (x alpha)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `v`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `d`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `x`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Check `alpha`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
5. Call `scaled::ratio` with the numerator factors `[v, d, d]` and the denominator factors `[x, alpha]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
6. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.

## boiling

What it calculates: the dimensionless number `boiling`, a named product of powers of its inputs. This is the definition of the number; the code does not derive it.

Equation: `q / (mass_flux h_fg)`. Every symbol is an argument of the function; the units of the arguments cancel, so the result has unit 1 when the arguments use one coherent unit system.

Steps the code does:

1. Check `q`: finite, 0 or greater. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
2. Check `mass_flux`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
3. Check `h_fg`: finite, greater than 0. The first argument in signature order that fails gives `Error::InvalidInput` with its name.
4. Call `scaled::ratio` with the numerator factors `[q]` and the denominator factors `[mass_flux, h_fg]`. It splits each factor with `frexp` into a mantissa and a binary exponent, multiplies or divides the running mantissa factor by factor, renormalises it after each step and adds the exponents (saturating). It then rebuilds the value with `ldexp`. A plain product that would overflow or underflow in the middle therefore still gives the right value.
5. If the rebuilt value is not finite, return `Error::NoValue`; otherwise return it.

Valid range and errors: as the checks above; `Error::InvalidInput` names the argument, `Error::NoValue` means the result overflows the float type. There is no iteration and no series.

Source: the formula is the defining product of the named number. The textbooks named in the register were not read (read: none), so no locator is written. No derivation is given: the number is a definition.
