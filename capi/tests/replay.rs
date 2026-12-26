//! Replays scoped fixtures against the Rust core with independent C error positions.
#![cfg(test)]
use core::ffi::c_char;
use ricemath_dimensional::{
    Dimension, Echelon, Error, Float, Fraction, catalog, convection, flow, forces, heat, mass,
    matrix, notation, nullspace, pi,
};
use ricemath_dimensional_capi::*;
use std::collections::BTreeMap;

type Decoded<T> = Result<T, String>;
type Check = (String, bool);
type Positions = &'static [(&'static str, i32)];
type Entry = (&'static str, usize, usize, Positions);
const MARK: i64 = -777;
// Positions transcribed from the C header, independently of the adapter's name lists.
#[rustfmt::skip]
const FLOATS: &[Entry] = &[
    ("reynolds",33,16,&[("rho",0),("v",1),("l",2),("mu",3)]),
    ("reynolds_kinematic",25,12,&[("v",0),("l",1),("nu",2)]),
    ("mach",20,7,&[("v",0),("c",1)]),
    ("froude",28,11,&[("v",0),("g",1),("l",2)]),
    ("euler",28,11,&[("dp",0),("rho",1),("v",2)]),
    ("strouhal",25,12,&[("f",0),("l",1),("v",2)]),
    ("knudsen",20,8,&[("lambda",0),("l",1)]),
    ("weber",33,16,&[("rho",0),("v",1),("l",2),("sigma",3)]),
    ("capillary",25,12,&[("mu",0),("v",1),("sigma",2)]),
    ("bond",33,16,&[("drho",0),("g",1),("l",2),("sigma",3)]),
    ("prandtl",25,13,&[("cp",0),("mu",1),("k",2)]),
    ("nusselt",25,12,&[("h",0),("l",1),("k",2)]),
    ("biot",25,12,&[("h",0),("l",1),("k",2)]),
    ("peclet",25,12,&[("v",0),("l",1),("alpha",2)]),
    ("stanton",32,15,&[("h",0),("rho",1),("v",2),("cp",3)]),
    ("fourier",29,12,&[("alpha",0),("t",1),("l",2)]),
    ("schmidt",20,8,&[("nu",0),("d",1)]),
    ("sherwood",25,12,&[("hm",0),("l",1),("d",2)]),
    ("lewis",20,8,&[("alpha",0),("d",1)]),
    ("mass_peclet",25,12,&[("v",0),("l",1),("d",2)]),
    ("grashof",36,20,&[("g",0),("beta",1),("dt",2),("l",3),("nu",4)]),
    ("rayleigh",40,24,&[("g",0),("beta",1),("dt",2),("l",3),("nu",4),("alpha",5)]),
    ("richardson",36,19,&[("g",0),("beta",1),("dt",2),("l",3),("v",4)]),
    ("eckert",27,11,&[("v",0),("cp",1),("dt",2)]),
    ("archimedes",0,0,&[("rho",0),("drho",1),("g",2),("l",3),("mu",4)]),
    ("galilei",0,0,&[("g",0),("l",1),("nu",2)]),
    ("morton",0,0,&[("g",0),("mu",1),("drho",2),("rho",3),("sigma",4)]),
    ("ohnesorge",0,0,&[("mu",0),("rho",1),("sigma",2),("l",3)]),
    ("dean",0,0,&[("rho",0),("v",1),("d",2),("mu",3),("dc",4)]),
    ("rossby",0,0,&[("v",0),("f",1),("l",2)]),
    ("ekman",0,0,&[("nu",0),("f",1),("l",2)]),
    ("cauchy",0,0,&[("rho",0),("v",1),("k_bulk",2)]),
    ("stokes_number",0,0,&[("tau",0),("v",1),("l",2)]),
    ("hartmann",0,0,&[("b",0),("l",1),("sigma_e",2),("mu",3)]),
    ("jakob",0,0,&[("cp",0),("dt",1),("h_fg",2)]),
    ("stefan",0,0,&[("cp",0),("dt",1),("l_f",2)]),
    ("graetz",0,0,&[("v",0),("d",1),("x",2),("alpha",3)]),
    ("boiling",0,0,&[("q",0),("mass_flux",1),("h_fg",2)]),
    ("damkohler",0,0,&[("k",0),("l",1),("v",2)]),
    ("thiele_modulus",0,0,&[("l",0),("k",1),("d",2)]),
    ("mass_stanton",0,0,&[("hm",0),("v",1)]),
    ("mass_biot",0,0,&[("hm",0),("l",1),("d",2)]),
];
#[rustfmt::skip]
const EXACT: &[Entry] = &[
    ("rank",26,4,&[("vars",0)]),
    ("product_dimension",89,26,&[("vars",0),("exponents",2)]),
    ("nullspace_basis",64,24,&[("vars",0),("out",2)]),
    ("default_repeating",44,23,&[("vars",0),("out",2)]),
    ("pi_groups",159,88,&[("vars",0),("repeating",2),("out",4)]),
    ("format_dimension",30,10,&[("d",0),("buf",1)]),
    ("parse_dimension",37,13,&[("text",0)]),
    ("catalog",23,0,&[("index",0)]),
    ("find",29,6,&[("symbol",0)]),
    ("echelon_form",0,0,&[("vars",0)]),
    ("repeating_by_preference",0,0,&[("vars",0),("order",2),("out",4)]),
    ("is_repeating_set",0,0,&[("vars",0),("repeating",2)]),
    ("pi_value",0,0,&[("group",0),("values",2)]),
    ("prototype_value",0,0,&[("group",0),("model",2),("prototype",4),("unknown",6)]),
];
fn expected(e: &Error, f: &str) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let entry = FLOATS.iter().chain(EXACT).find(|e| e.0 == f).unwrap();
            1 + 256 * (entry.3.iter().find(|p| p.0 == *name).unwrap().1 + 1)
        }
        Error::NoValue { .. } => 2,
        _ => 5,
    }
}
const ZERO_DETAIL: RmDimensionalErrorDetail = RmDimensionalErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.,
    found_value: 0.,
    field: [0; 32],
    reason: [0; 128],
};
fn call<T: Clone + PartialEq>(
    out: &mut T,
    marker: &T,
    invoke: impl Fn(&mut T, *mut RmDimensionalErrorDetail) -> i32,
) -> (i32, RmDimensionalErrorDetail) {
    let mut detail = RmDimensionalErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 77,
        found: 77,
        index: 77,
        expected_value: 77.,
        found_value: 77.,
        field: [120; 32],
        reason: [120; 128],
    };
    let code = invoke(out, &raw mut detail);
    if code != 0 {
        let mut fresh = marker.clone();
        assert_eq!(invoke(&mut fresh, core::ptr::null_mut()), code);
        assert!(fresh == *marker);
    }
    (code, detail)
}
fn names(f: &str) -> Vec<&str> {
    let entry = FLOATS.iter().chain(EXACT).find(|e| e.0 == f).unwrap();
    match f {
        "rank" | "echelon_form" => vec!["vars", "vars_len", "out"],
        "product_dimension" => vec!["vars", "vars_len", "exponents", "exponents_len", "out"],
        "nullspace_basis" | "default_repeating" => {
            vec!["vars", "vars_len", "out", "out_len", "out_count"]
        }
        "pi_groups" => vec![
            "vars",
            "vars_len",
            "repeating",
            "repeating_len",
            "out",
            "out_len",
            "out_count",
        ],
        "format_dimension" => vec!["d", "buf", "buf_len", "text_len"],
        "parse_dimension" => vec!["text", "text_len", "out"],
        "find" => vec!["symbol", "symbol_len", "out"],
        "repeating_by_preference" => {
            vec![
                "vars",
                "vars_len",
                "order",
                "order_len",
                "out",
                "out_len",
                "out_count",
            ]
        }
        "is_repeating_set" => vec!["vars", "vars_len", "repeating", "repeating_len", "out"],
        "pi_value" => vec!["group", "group_len", "values", "values_len", "out"],
        "prototype_value" => vec![
            "group",
            "group_len",
            "model",
            "model_len",
            "prototype",
            "prototype_len",
            "unknown",
            "out",
        ],
        _ => entry.3.iter().map(|p| p.0).chain(["out"]).collect(),
    }
}
fn checked<T: PartialEq>(
    f: &str,
    result: Result<T, Error>,
    (code, detail): (i32, RmDimensionalErrorDetail),
    out: &T,
    marker: &T,
) -> Check {
    match result {
        Ok(want) => {
            assert_eq!(detail, ZERO_DETAIL, "{f}: success detail");
            ("-".into(), code == 0 && *out == want)
        }
        Err(e) => {
            assert_eq!(
                detail,
                fault_of(&e, &names(f)).detail(),
                "{f}: error detail"
            );
            let label = match &e {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::NoValue { .. } => "NoValue".into(),
                _ => "unknown".into(),
            };
            (label, code == expected(&e, f) && out == marker)
        }
    }
}
macro_rules! c {
    ($out:ident, $marker:expr; $f:ident($($a:expr),* $(,)?)) => {{
        call(&mut $out, &$marker, |$out, detail| {
            // SAFETY: locals live through the call; lengths match their allocations.
            unsafe { $f($($a,)* detail) }
        })
    }};
}
macro_rules! invoke {
    (2, $f:path, $a:ident $(, $tail:expr)*) => { $f($a[0],$a[1] $(,$tail)*) };
    (3, $f:path, $a:ident $(, $tail:expr)*) => { $f($a[0],$a[1],$a[2] $(,$tail)*) };
    (4, $f:path, $a:ident $(, $tail:expr)*) => { $f($a[0],$a[1],$a[2],$a[3] $(,$tail)*) };
    (5, $f:path, $a:ident $(, $tail:expr)*) => { $f($a[0],$a[1],$a[2],$a[3],$a[4] $(,$tail)*) };
    (6, $f:path, $a:ident $(, $tail:expr)*) => { $f($a[0],$a[1],$a[2],$a[3],$a[4],$a[5] $(,$tail)*) };
}
#[rustfmt::skip]
fn numbers<T: core::str::FromStr>(s: &str) -> Decoded<Vec<T>> {
    s.split(',').map(|v| v.parse().map_err(|_| format!("bad number {v:?}"))).collect()
}
#[rustfmt::skip]
fn float_row(f: &str, s: &str, small: bool) -> Decoded<Check> {
    macro_rules! run {
        ($t:ty, $result:path, $c:ident, $n:tt, $name:expr, $text:expr) => {{
            let a: Vec<$t> = numbers::<f64>($text)?.into_iter().map(<$t>::from_f64).collect();
            if a.len() != $n { return Err("wrong argument count".into()); }
            let marker = <$t>::from_f64(-777.25);
            let mut out = marker;
            // SAFETY: out is writable and the call holds no input pointers.
            let code = call(&mut out, &marker, |out, detail| {
                // SAFETY: out and detail are writable locals; inputs are scalars.
                unsafe { invoke!($n, $c, a, &raw mut *out, detail) }
            });
            checked($name, invoke!($n, $result, a).map(<$t>::to_bits), code, &out.to_bits(), &marker.to_bits())
        }};
    }
    macro_rules! row {
        ($result:path, $c64:ident, $c32:ident, $n:tt) => {
            (stringify!($c64).strip_prefix("rm_dimensional_").unwrap(), |s, small| {
                let f = stringify!($c64).strip_prefix("rm_dimensional_").unwrap();
                Ok(if small { run!(f32, $result, $c32, $n, f, s) } else { run!(f64, $result, $c64, $n, f, s) })
            })
        };
    }
    type Runner = fn(&str, bool) -> Decoded<Check>;
    let rows: [(&str, Runner);42] = [
    row!(flow::reynolds, rm_dimensional_reynolds, rm_dimensional_reynolds_f32, 4),
    row!(flow::reynolds_kinematic, rm_dimensional_reynolds_kinematic, rm_dimensional_reynolds_kinematic_f32, 3),
    row!(flow::mach, rm_dimensional_mach, rm_dimensional_mach_f32, 2),
    row!(flow::froude, rm_dimensional_froude, rm_dimensional_froude_f32, 3),
    row!(flow::euler, rm_dimensional_euler, rm_dimensional_euler_f32, 3),
    row!(forces::strouhal, rm_dimensional_strouhal, rm_dimensional_strouhal_f32, 3),
    row!(forces::knudsen, rm_dimensional_knudsen, rm_dimensional_knudsen_f32, 2),
    row!(forces::weber, rm_dimensional_weber, rm_dimensional_weber_f32, 4),
    row!(forces::capillary, rm_dimensional_capillary, rm_dimensional_capillary_f32, 3),
    row!(forces::bond, rm_dimensional_bond, rm_dimensional_bond_f32, 4),
    row!(heat::prandtl, rm_dimensional_prandtl, rm_dimensional_prandtl_f32, 3),
    row!(heat::nusselt, rm_dimensional_nusselt, rm_dimensional_nusselt_f32, 3),
    row!(heat::biot, rm_dimensional_biot, rm_dimensional_biot_f32, 3),
    row!(heat::peclet, rm_dimensional_peclet, rm_dimensional_peclet_f32, 3),
    row!(heat::stanton, rm_dimensional_stanton, rm_dimensional_stanton_f32, 4),
    row!(heat::fourier, rm_dimensional_fourier, rm_dimensional_fourier_f32, 3),
    row!(mass::schmidt, rm_dimensional_schmidt, rm_dimensional_schmidt_f32, 2),
    row!(mass::sherwood, rm_dimensional_sherwood, rm_dimensional_sherwood_f32, 3),
    row!(mass::lewis, rm_dimensional_lewis, rm_dimensional_lewis_f32, 2),
    row!(mass::mass_peclet, rm_dimensional_mass_peclet, rm_dimensional_mass_peclet_f32, 3),
    row!(convection::grashof, rm_dimensional_grashof, rm_dimensional_grashof_f32, 5),
    row!(convection::rayleigh, rm_dimensional_rayleigh, rm_dimensional_rayleigh_f32, 6),
    row!(convection::richardson, rm_dimensional_richardson, rm_dimensional_richardson_f32, 5),
    row!(convection::eckert, rm_dimensional_eckert, rm_dimensional_eckert_f32, 3),
    row!(forces::archimedes, rm_dimensional_archimedes, rm_dimensional_archimedes_f32, 5),
    row!(forces::galilei, rm_dimensional_galilei, rm_dimensional_galilei_f32, 3),
    row!(forces::morton, rm_dimensional_morton, rm_dimensional_morton_f32, 5),
    row!(forces::ohnesorge, rm_dimensional_ohnesorge, rm_dimensional_ohnesorge_f32, 4),
    row!(forces::dean, rm_dimensional_dean, rm_dimensional_dean_f32, 5),
    row!(forces::rossby, rm_dimensional_rossby, rm_dimensional_rossby_f32, 3),
    row!(forces::ekman, rm_dimensional_ekman, rm_dimensional_ekman_f32, 3),
    row!(forces::cauchy, rm_dimensional_cauchy, rm_dimensional_cauchy_f32, 3),
    row!(forces::stokes_number, rm_dimensional_stokes_number, rm_dimensional_stokes_number_f32, 3),
    row!(forces::hartmann, rm_dimensional_hartmann, rm_dimensional_hartmann_f32, 4),
    row!(heat::jakob, rm_dimensional_jakob, rm_dimensional_jakob_f32, 3),
    row!(heat::stefan, rm_dimensional_stefan, rm_dimensional_stefan_f32, 3),
    row!(heat::graetz, rm_dimensional_graetz, rm_dimensional_graetz_f32, 4),
    row!(heat::boiling, rm_dimensional_boiling, rm_dimensional_boiling_f32, 3),
    row!(mass::damkohler, rm_dimensional_damkohler, rm_dimensional_damkohler_f32, 3),
    row!(mass::thiele_modulus, rm_dimensional_thiele_modulus, rm_dimensional_thiele_modulus_f32, 3),
    row!(mass::mass_stanton, rm_dimensional_mass_stanton, rm_dimensional_mass_stanton_f32, 2),
    row!(mass::mass_biot, rm_dimensional_mass_biot, rm_dimensional_mass_biot_f32, 3),
    ];
    let run = rows.iter().find(|r| r.0 == f).ok_or("unknown float function")?.1;
    run(s, small)
}
#[rustfmt::skip]
fn size(v: i64) -> Decoded<usize> { usize::try_from(v).map_err(|_| "bad length".into()) }
#[rustfmt::skip]
fn dim(v: &[i64]) -> Decoded<Dimension> {
    let exponents: Vec<i32> = v.iter().map(|e| i32::try_from(*e).map_err(|_| "bad exponent".into())).collect::<Decoded<_>>()?;
    Ok(Dimension { exponents: exponents.try_into().map_err(|_| "expected 7 exponents")? })
}
#[rustfmt::skip]
fn variables(v: &[i64]) -> Decoded<(Vec<Dimension>, &[i64])> {
    let n = size(*v.first().ok_or("missing n")?)?;
    let end = n.checked_mul(7).and_then(|x| x.checked_add(1)).ok_or("large n")?;
    let dims = v.get(1..end).ok_or("short variables")?.chunks_exact(7).map(dim).collect::<Decoded<_>>()?;
    Ok((dims, v.get(end..).ok_or("missing rest")?))
}
#[rustfmt::skip]
fn number_marker() -> RmDimensionalNumber {
    let factor = RmDimensionalFactor { dimension: dimension_of(&Dimension { exponents: [77;7] }), exponent: 77, name: [77;8] };
    RmDimensionalNumber { symbol: [77;8], name: [77;32], function: [77;16], definition: [77;32], denominator: 77, factor_count: 77, factors: [factor;6] }
}
#[rustfmt::skip]
fn text_row(f: &str, s: &str) -> Decoded<Check> {
    if f == "parse_dimension" {
        let marker = dimension_of(&Dimension { exponents: [77;7] });
        let mut out = marker;
        let code = c!(out, marker; rm_dimensional_parse_dimension(s.as_ptr().cast(), s.len(), &raw mut *out));
        return Ok(checked(f, notation::parse_dimension(s).map(|d| dimension_of(&d)), code, &out, &marker));
    }
    let marker = number_marker();
    let mut out = marker;
    let (result, code) = if f == "find" {
        (catalog::find(s), c!(out, marker; rm_dimensional_find(s.as_ptr().cast(), s.len(), &raw mut *out)))
    } else {
        let index = s.parse::<usize>().map_err(|_| "bad catalog index")?;
        (Ok(catalog().get(index).ok_or("catalog index out of range")?), c!(out, marker; rm_dimensional_catalog(index, &raw mut *out)))
    };
    let converted = result.map(number_of);
    Ok(match converted {
        Ok(None) => ("-".into(), code.0 == 5 && out == marker),
        other => checked(f, other.map(|v| v.unwrap()), code, &out, &marker),
    })
}
#[rustfmt::skip]
fn exact_row(f: &str, s: &str) -> Decoded<Check> {
    if matches!(f, "parse_dimension" | "find" | "catalog") { return text_row(f,s); }
    let a = numbers::<i64>(s)?;
    if f == "format_dimension" {
        if a.len() != 8 { return Err("bad format args".into()); }
        let d = dim(&a[..7])?;
        let len = size(a[7])?;
        let mut buf = vec![0;len];
        let result = notation::format_dimension(d, &mut buf).map(|t| {
            let mut want: Vec<c_char> = vec![77;len+2];
            for (slot,b) in want.iter_mut().zip(t.bytes().chain(core::iter::once(0))) { *slot = c_char::from_ne_bytes([b]); }
            (t.len(),want)
        });
        let marker = (777,vec![77;len+2]);
        let mut out = marker.clone();
        let cd = dimension_of(&d);
        let code = c!(out, marker; rm_dimensional_format_dimension(&raw const cd,out.1.as_mut_ptr(),len+1,&raw mut out.0));
        return Ok(checked(f,result,code,&out,&marker));
    }
    let (vars,rest) = variables(&a)?;
    let cv: Vec<_> = vars.iter().map(dimension_of).collect();
    let (v,n) = (cv.as_ptr(),cv.len());
    if f == "rank" {
        let mut out = 777;
        let code = c!(out, 777; rm_dimensional_rank(v,n,&raw mut *out));
        let mut check = checked(f,matrix::rank(&vars),code,&out,&777);
        let marker = RmDimensionalEchelon { entries: [[RmDimensionalRational { num: MARK, den: MARK };16];7], pivots: [77;7], rank:77, variables:77 };
        let mut out = marker;
        let code = c!(out, marker; rm_dimensional_echelon_form(v,n,&raw mut *out));
        check.1 &= checked("echelon_form",Echelon::new(&vars).map(|e| echelon_of(&e)),code,&out,&marker).1;
        return Ok(check);
    }
    if f == "product_dimension" {
        let marker = dimension_of(&Dimension { exponents:[77;7] });
        let mut out = marker;
        let code = c!(out, marker; rm_dimensional_product_dimension(v,n,rest.as_ptr(),rest.len(),&raw mut *out));
        return Ok(checked(f,matrix::product_dimension(&vars,rest).map(|d| dimension_of(&d)),code,&out,&marker));
    }
    let len = size(*rest.last().ok_or("missing output length")?)?;
    macro_rules! rows {
        ($mark:expr, $result:expr, $convert:expr, $cf:ident $(, $arg:expr)*) => {{
            let mut want = vec![$mark;len+1];
            let result = $result(&mut want[..len]);
            let convert = $convert;
            let marker = (777,convert(vec![$mark;len+1]));
            let mut out = marker.clone();
            let code = c!(out, marker; $cf(v,n,$($arg,)*out.1.as_mut_ptr(),len,&raw mut out.0));
            Ok(checked(f,result.map(|k| (k,convert(want))),code,&out,&marker))
        }};
    }
    match f {
        "nullspace_basis" => rows!([MARK;16], |o: &mut [[i64;16]]| nullspace::nullspace_basis(&vars,o), |v| v, rm_dimensional_nullspace_basis),
        "default_repeating" => rows!(777_usize, |o: &mut [usize]| pi::default_repeating(&vars,o), |v| v, rm_dimensional_default_repeating),
        "pi_groups" => {
            let count = size(*rest.first().ok_or("missing repeating count")?)?;
            let rep = rest.get(1..1+count).ok_or("short repeating")?.iter().map(|i| size(*i)).collect::<Decoded<Vec<_>>>()?;
            rows!([Fraction::from_int(i128::from(MARK));16], |o: &mut [[Fraction;16]]| pi::pi_groups(&vars,&rep,o), |v: Vec<[Fraction;16]>| v.into_iter().map(|r| r.map(|x| rational_of(&x))).collect::<Vec<_>>(), rm_dimensional_pi_groups, rep.as_ptr(),rep.len())
        }
        _ => Err("unknown exact function".into()),
    }
}
#[rustfmt::skip]
fn replay_file(file: &str, text: &str, entries: &[Entry], small: bool) -> Decoded<()> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let column = |name| columns.iter().position(|c| *c == name).ok_or_else(|| format!("missing column {name}"));
    let (fi,ai,ei) = (column("function")?,column("args")?,column("error")?);
    let mut counts = BTreeMap::<&str,(usize,usize)>::new();
    let mut failures = Vec::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != columns.len() { return Err(format!("{file}: malformed row {line:?}")); }
        let (f,args,error) = (fields[fi],fields[ai],fields[ei]);
        if !entries.iter().any(|e| e.0 == f) { continue; }
        let result = if file == "exact.tsv" { exact_row(f,args) } else { float_row(f,args,small) };
        let (label,equal) = result.map_err(|e| format!("{file} {f}({args}): {e}"))?;
        let count = counts.entry(f).or_default();
        count.0 += 1;
        count.1 += usize::from(label != "-");
        if (!equal || label != error) && failures.len() < 20 { failures.push(format!("{file} {f}({args}): C/result mismatch or error {label}, fixture {error}")); }
    }
    for &(f,rows,errors,_) in entries {
        if rows == 0 { continue; }
        let got = counts.get(f).copied().unwrap_or_default();
        println!("{file} {f}: {} rows, {} error rows",got.0,got.1);
        if got != (rows,errors) && failures.len() < 20 { failures.push(format!("{file} {f}: counts {got:?}, expected {rows}/{errors}")); }
    }
    let total = counts.values().fold((0,0),|a,c| (a.0+c.0,a.1+c.1));
    let want = if file == "exact.tsv" { (501,194) } else { (660,311) };
    println!("{file}: {} rows, {} error rows; {} error rows checked with a struct",total.0,total.1,total.1);
    if total != want && failures.len() < 20 { failures.push(format!("{file}: total {total:?}, expected {want:?}")); }
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}
#[rustfmt::skip]
fn similarity_row(f: &str, s: &str, small: bool) -> Decoded<Check> {
    macro_rules! run {
        ($t:ty, $pi:ident, $proto:ident) => {{
            let tokens: Vec<&str> = s.split(',').collect();
            let n = size(tokens.first().ok_or("missing n")?.parse::<i64>().map_err(|_| "bad n")?)?;
            let group = tokens.get(1..1 + n).ok_or("short group")?.iter()
                .map(|t| t.parse::<i64>().map_err(|_| "bad numerator".to_string()).and_then(|v| Fraction::new(i128::from(v), 2).ok_or_else(|| "no fraction".to_string())))
                .collect::<Decoded<Vec<_>>>()?;
            let cg: Vec<_> = group.iter().map(rational_of).collect();
            let rest = &tokens[1 + n..];
            let floats = |t: &[&str]| -> Decoded<Vec<$t>> { if t.is_empty() { return Ok(Vec::new()); } Ok(numbers::<f64>(&t.join(","))?.into_iter().map(<$t>::from_f64).collect()) };
            let marker = <$t>::from_f64(-777.25);
            let mut out = marker;
            if f == "pi_value" {
                let values = if rest.is_empty() { Vec::new() } else { floats(rest)? };
                let code = call(&mut out, &marker, |out, detail| {
                    // SAFETY: group and values outlive the call; lengths match; out and detail are writable.
                    unsafe { $pi(cg.as_ptr(), cg.len(), values.as_ptr(), values.len(), &raw mut *out, detail) }
                });
                checked(f, pi::pi_value(&group, &values).map(<$t>::to_bits), code, &out.to_bits(), &marker.to_bits())
            } else {
                let model = floats(rest.get(..n).ok_or("short model")?)?;
                let prototype = floats(rest.get(n..2 * n).ok_or("short prototype")?)?;
                let unknown = rest.get(2 * n).ok_or("missing unknown")?.parse::<usize>().map_err(|_| "bad unknown")?;
                let code = call(&mut out, &marker, |out, detail| {
                    // SAFETY: all slices outlive the call; lengths match; out and detail are writable.
                    unsafe { $proto(cg.as_ptr(), cg.len(), model.as_ptr(), model.len(), prototype.as_ptr(), prototype.len(), unknown, &raw mut *out, detail) }
                });
                checked(f, pi::prototype_value(&group, &model, &prototype, unknown).map(<$t>::to_bits), code, &out.to_bits(), &marker.to_bits())
            }
        }};
    }
    Ok(if small {
        run!(f32, rm_dimensional_pi_value_f32, rm_dimensional_prototype_value_f32)
    } else {
        run!(f64, rm_dimensional_pi_value, rm_dimensional_prototype_value)
    })
}
#[rustfmt::skip]
fn repeating_row(f: &str, s: &str) -> Decoded<Check> {
    let a = numbers::<i64>(s)?;
    let (vars, rest) = variables(&a)?;
    let cv: Vec<_> = vars.iter().map(dimension_of).collect();
    let (v, n) = (cv.as_ptr(), cv.len());
    if f == "is_repeating_set" {
        let indices = rest.get(1..).ok_or("missing count")?.iter().map(|i| size(*i)).collect::<Decoded<Vec<_>>>()?;
        let mut out = 777;
        let code = c!(out, 777; rm_dimensional_is_repeating_set(v, n, indices.as_ptr(), indices.len(), &raw mut *out));
        return Ok(checked(f, pi::is_repeating_set(&vars, &indices).map(usize::from), code, &out, &777));
    }
    let len = size(*rest.last().ok_or("missing output length")?)?;
    let order = rest[..rest.len() - 1].iter().map(|i| size(*i)).collect::<Decoded<Vec<_>>>()?;
    let mut want = vec![777_usize; len];
    let result = pi::repeating_by_preference(&vars, &order, &mut want);
    let marker = (777_usize, vec![777_usize; len]);
    let mut out = marker.clone();
    let code = c!(out, marker; rm_dimensional_repeating_by_preference(v, n, order.as_ptr(), order.len(), out.1.as_mut_ptr(), len, &raw mut out.0));
    Ok(checked(f, result.map(|k| (k, want)), code, &out, &marker))
}
#[rustfmt::skip]
fn replay_data(file: &str, text: &str, small: bool, functions: &[&str]) -> Decoded<()> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let column = |name| columns.iter().position(|c| *c == name).ok_or_else(|| format!("missing column {name}"));
    let (fi, ai, ei) = (column("function")?, column("args")?, column("error")?);
    let mut counts = BTreeMap::<&str, (usize, usize)>::new();
    let mut failures = Vec::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != columns.len() { return Err(format!("{file}: malformed row {line:?}")); }
        let (f, args, error) = (fields[fi], fields[ai], fields[ei]);
        let result = match f {
            "pi_value" | "prototype_value" => similarity_row(f, args, small),
            "repeating_by_preference" | "is_repeating_set" => repeating_row(f, args),
            _ => float_row(f, args, small),
        };
        let (label, equal) = result.map_err(|e| format!("{file} {f}({args}): {e}"))?;
        let count = counts.entry(f).or_default();
        count.0 += 1;
        count.1 += usize::from(label != "-");
        if (!equal || label != error) && failures.len() < 20 { failures.push(format!("{file} {f}({args}): C/result mismatch or error {label}, fixture {error}")); }
    }
    for f in functions {
        let got = counts.get(f).copied().unwrap_or_default();
        println!("{file} {f}: {} rows, {} error rows", got.0, got.1);
        if got.0 == 0 { failures.push(format!("{file} {f}: no row replayed")); }
    }
    let unlisted: Vec<_> = counts.keys().filter(|k| !functions.contains(k)).collect();
    if !unlisted.is_empty() { failures.push(format!("{file}: functions not listed {unlisted:?}")); }
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}
const FORCES2: &[&str] = &["archimedes", "galilei", "morton", "ohnesorge", "dean"];
const FORCES3: &[&str] = &["rossby", "ekman", "cauchy", "stokes_number", "hartmann"];
const HEAT2: &[&str] = &["jakob", "stefan", "graetz", "boiling"];
const MASS2: &[&str] = &["damkohler", "thiele_modulus", "mass_stanton", "mass_biot"];
const REPEATING: &[&str] = &["repeating_by_preference", "is_repeating_set"];
const SIMILARITY: &[&str] = &["pi_value", "prototype_value"];
#[rustfmt::skip]
fn replay_extensions(mutate: impl Fn(&str, &str) -> String) -> Decoded<()> {
    macro_rules! f { ($n:literal) => { mutate($n, include_str!(concat!("../../tests/data/", $n))) }; }
    let results = [
        replay_data("forces2.tsv", &f!("forces2.tsv"), false, FORCES2),
        replay_data("forces2_f32.tsv", &f!("forces2_f32.tsv"), true, FORCES2),
        replay_data("forces3.tsv", &f!("forces3.tsv"), false, FORCES3),
        replay_data("forces3_f32.tsv", &f!("forces3_f32.tsv"), true, FORCES3),
        replay_data("heat2.tsv", &f!("heat2.tsv"), false, HEAT2),
        replay_data("heat2_f32.tsv", &f!("heat2_f32.tsv"), true, HEAT2),
        replay_data("mass2.tsv", &f!("mass2.tsv"), false, MASS2),
        replay_data("mass2_f32.tsv", &f!("mass2_f32.tsv"), true, MASS2),
        replay_data("repeating.tsv", &f!("repeating.tsv"), false, REPEATING),
        replay_data("similarity.tsv", &f!("similarity.tsv"), false, SIMILARITY),
        replay_data("similarity_f32.tsv", &f!("similarity_f32.tsv"), true, SIMILARITY),
    ];
    let errors: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    let lines: Vec<_> = errors.iter().flat_map(|e| e.lines()).take(20).collect();
    if lines.is_empty() { Ok(()) } else { Err(lines.join("\n")) }
}
/// Given tests/data/*.tsv, every extension row is replayed in f64 and f32 through C.
#[test]
fn replay_extensions_match_core_and_fixture_errors() -> Decoded<()> {
    replay_extensions(|_, text| text.to_string())
}
/// Given a wrong result injected by a probe (a changed error column, a dropped function), the replay fails.
#[test]
fn replay_extensions_reject_injected_wrong_results() {
    for file in [
        "forces2.tsv",
        "similarity.tsv",
        "repeating.tsv",
        "heat2_f32.tsv",
    ] {
        let wrong_error = replay_extensions(|name, text| {
            if name == file {
                text.replacen("\t-\t", "\tNoValue\t", 1)
            } else {
                text.to_string()
            }
        });
        assert!(wrong_error.is_err(), "{file}: a wrong error column passed");
        let dropped = replay_extensions(|name, text| {
            if name == file {
                text.lines()
                    .filter(|l| !l.contains("\t-\t") || l.starts_with(['#', 'f']))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                text.to_string()
            }
        });
        assert!(dropped.is_err(), "{file}: dropped rows passed");
    }
}
#[test]
#[rustfmt::skip]
fn replay() -> Decoded<()> {
    let results = [
        replay_file("values.tsv", include_str!("../../tests/fixtures/values.tsv"), FLOATS, false),
        replay_file("values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), FLOATS, true),
        replay_file("exact.tsv", include_str!("../../tests/fixtures/exact.tsv"), EXACT, false),
    ];
    let errors: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    let lines: Vec<_> = errors.iter().flat_map(|e| e.lines()).take(20).collect();
    if lines.is_empty() { Ok(()) } else { Err(lines.join("\n")) }
}
