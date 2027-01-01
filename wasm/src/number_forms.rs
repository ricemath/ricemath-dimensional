//! Exact integer transport for the generated ratio adapters. Each i64 uses two u32 limbs.
use super::{COUNT, Fault, core, int};
use ricemath_dimensional::{Error, ExactNumber, Fraction, convection, flow, forces, heat, mass};

fn integer(parts: &[f64]) -> Result<i64, Fault> {
    let [low, high] = parts else {
        return Err(COUNT);
    };
    let low = u32::try_from(int(*low)?).map_err(|_| COUNT)?;
    let high = u32::try_from(int(*high)?).map_err(|_| COUNT)?;
    let bytes = (u64::from(low) | (u64::from(high) << 32)).to_le_bytes();
    Ok(i64::from_le_bytes(bytes))
}

fn inputs<const N: usize>(
    args: &[f64],
    rounded: bool,
    names: &[&'static str],
) -> Result<[Fraction; N], Fault> {
    if args.len() != N * 4 {
        return Err(COUNT);
    }
    let mut values = [Fraction::from_int(0); N];
    for ((value, parts), name) in values.iter_mut().zip(args.chunks_exact(4)).zip(names) {
        let (numerator, denominator) = parts.split_at_checked(2).ok_or(COUNT)?;
        let (num, den) = (integer(numerator)?, integer(denominator)?);
        let invalid = || Error::InvalidInput {
            name,
            reason: "zero denominator or integer not exactly representable in f64",
        };
        let fraction = core(
            Fraction::new(i128::from(num), i128::from(den)).ok_or_else(invalid),
            names,
        )?;
        if rounded && fraction.denom() == 1 {
            let whole = u64::try_from(fraction.numer().unsigned_abs())
                .map_err(|_| Fault::Core(super::fault_of(&invalid(), names)))?;
            if whole.to_f64().is_none() {
                return core(Err(invalid()), names);
            }
        }
        *value = fraction;
    }
    Ok(values)
}

fn push_integer(out: &mut Vec<f64>, value: i128) {
    for bytes in value.to_le_bytes().chunks_exact(4) {
        let mut limb = [0; 4];
        limb.copy_from_slice(bytes);
        out.push(f64::from(u32::from_le_bytes(limb)));
    }
}

macro_rules! ratio_forms {
    (exact { $( $name:literal => $module:ident::$function:ident($($arg:ident),+); )* }
     rounded { $( $rname:literal => $rmodule:ident::$rfunction:ident($($rarg:ident),+); )* }) => {
        pub(super) fn call(name: &[u8], args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            match name {
                $( $name => {
                    let names = &[$(stringify!($arg)),+];
                    let [$($arg),+] = inputs(args, false, names)?;
                    let value = core($module::$function($($arg),+), names)?;
                    push_integer(out, value.numer());
                    push_integer(out, value.denom());
                    Ok(())
                }, )*
                $( $rname => {
                    let names = &[$(stringify!($rarg)),+];
                    let [$($rarg),+] = inputs(args, true, names)?;
                    out.push(core($rmodule::$rfunction($($rarg),+), names)?);
                    Ok(())
                }, )*
                _ => Err(Fault::BadCall("no ratio form for this function")),
            }
        }
    };
}
include!("number_forms_generated.rs");
