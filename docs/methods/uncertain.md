# Methods of the uncertain module (src/uncertain.rs). Written from the code.

`Measured<T>` is a pair: a nominal value and a standard deviation in the same unit. These four functions only build the pair and read it back; the propagation formulas of the module are not part of this section.

## Measured::new

What it calculates: a `Measured` from a value and a standard deviation. Steps: check the standard deviation with `check_std_dev` (it must be finite and not negative), store both. The value is not checked here; the function that receives the pair checks it. Errors: `UncertainError::BadStdDev` for a negative or non-finite standard deviation. A definition: no formula.

## Measured::exact

What it calculates: a `Measured` with the given value and standard deviation 0. Step: store `value` and `T::ZERO`. It cannot fail.

## Measured::value

Returns the stored nominal value. It cannot fail.

## Measured::std_dev

Returns the stored standard deviation, in the same unit as the value. It cannot fail.
