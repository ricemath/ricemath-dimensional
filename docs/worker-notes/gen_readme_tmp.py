"""Scratch generator for python/README.md. Removed from the work tree after use."""
import contextlib, io, re, sys
sys.path.insert(0, "python"); sys.path.insert(0, "tools")
import check_pages as cp
import pyrmathdimensional as dim

md = open("docs/pages/functions.md", encoding="utf-8").read()
stub = open("python/pyrmathdimensional/__init__.pyi", encoding="utf-8").read()
base = "https://github.com/ricemath/ricemath-dimensional/blob/main/"

groups, secs = [], {}
for blk in re.split(r"(?=^#{2,3} )", md, flags=re.M):
    if blk.startswith("## "):
        groups.append([blk.split("\n", 1)[0][3:].strip(), []])
    elif blk.startswith("### "):
        nm = blk.split("\n", 1)[0][4:].strip(" `")
        if re.fullmatch(r"[a-z_0-9]+", nm) and nm not in secs:
            secs[nm] = blk
            groups[-1][1].append(nm)


def field(name, label):
    m = re.search(rf"\*\*{label}:\*\*[ \t]*\n?(.*?)(?=\n\*\*[A-Z]|\Z)", secs[name], re.S)
    return m[1].strip()


sigs = {}
for m in re.finditer(r"^def (\w+)\((.*?)\) -> (.*?): \.\.\.$", stub, re.M | re.S):
    args = " ".join(m[2].split()).rstrip(",").replace("( ", "(")
    sigs[m[1]] = f"{m[1]}({args}) -> {m[3]}"
catalog = {n.function: n for n in dim.catalog()}


def run(code):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        exec(code, {})
    return out.getvalue()


V = 'variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]'
DIMS = ("`Sequence[Sequence[int]]`", "exponents of M, L, T, I, Θ, N, J",
        "one dimension for each variable; each dimension has 7 integer exponents",
        "1 to 16 variables; each exponent from -16 to 16")


def inv(cause, fix):
    return ("InvalidInputError", "ValueError", cause, fix)


NOV = ("NoValueError", "ArithmeticError", "The result does not fit the number type.",
       "Use smaller or larger values, or a different unit system.")
VARS_ERR = inv("`vars_` has no variable, has more than 16, or has an exponent outside -16 to 16 (`error.name` is `vars`).",
               "Give 1 to 16 dimensions with exponents from -16 to 16.")
GP = ("`Sequence[Fraction | int]`", "none")
special = {
    "rank": dict(
        inputs=[("vars_",) + DIMS], result="`int`: the number of independent variable dimensions.",
        errors=[VARS_ERR], code=V + "\nprint(dim.rank(variables))"),
    "product_dimension": dict(
        inputs=[("vars_",) + DIMS, ("exponents", "`Sequence[int]`", "none", "one integer power for each variable", "same length as `vars_`")],
        result="`tuple[int, ...]`: the 7 exponents of the product dimension.",
        errors=[VARS_ERR, inv("The lists have different lengths, or a resulting exponent does not fit in a 32-bit integer.", "Give one power for each variable, and smaller powers.")],
        code=V + "\nprint(dim.product_dimension(variables, [1, 1, 1, -1]))"),
    "nullspace_basis": dict(
        inputs=[("vars_",) + DIMS, ("out", "`int`", "rows", "the most rows to return", "at least the number of variables minus the rank")],
        result="`tuple[tuple[int, ...], ...]`: one row for each independent combination. Each row has one integer power for each variable.",
        errors=[VARS_ERR, inv("`out` is too small (`error.name` is `out`), or an exact result is too large for the integer type.", "Raise `out`, or use smaller exponents.")],
        code=V + "\nprint(dim.nullspace_basis(variables, 3))"),
    "default_repeating": dict(
        inputs=[("vars_",) + DIMS, ("out", "`int`", "indices", "the most indices to return", "at least the rank of the variables")],
        result="`tuple[int, ...]`: the positions (counting from 0) of the first independent variables, in input order.",
        errors=[VARS_ERR, inv("`out` is smaller than the rank.", "Raise `out` to at least the rank.")],
        code=V + "\nprint(dim.default_repeating(variables, 3))"),
    "repeating_by_preference": dict(
        inputs=[("vars_",) + DIMS, ("order", "`Sequence[int]`", "none", "every variable position exactly once, most preferred first", "a permutation of 0 to n-1"),
                ("out", "`int`", "indices", "the most indices to return", "at least the rank of the variables")],
        result="`tuple[int, ...]`: positions (counting from 0) of independent variables, in your order of preference.",
        errors=[VARS_ERR, inv("`order` is not a permutation of the variable positions, or `out` is smaller than the rank.", "Give each position once, and raise `out`.")],
        code=V + "\nprint(dim.repeating_by_preference(variables, [3, 2, 1, 0], 3))"),
    "is_repeating_set": dict(
        inputs=[("vars_",) + DIMS, ("repeating", "`Sequence[int]`", "none", "positions of the chosen variables (counting from 0)", "distinct; each less than the number of variables")],
        result="`bool`: `True` when the chosen variables are independent and their count equals the rank. `False` otherwise.",
        errors=[VARS_ERR, inv("A position occurs twice or is outside the variable list.", "Give distinct positions inside the list.")],
        code=V + "\nprint(dim.is_repeating_set(variables, [0, 1, 2]))"),
    "pi_groups": dict(
        inputs=[("vars_",) + DIMS, ("repeating", "`Sequence[int]`", "none", "positions of the repeating variables (counting from 0)", "as many as the rank; distinct; independent"),
                ("out", "`int`", "rows", "the most rows to return", "at least the number of variables minus the rank")],
        result="`tuple[tuple[Fraction, ...], ...]`: one row for each non-repeating variable. Each row has one `fractions.Fraction` power for each variable.",
        errors=[VARS_ERR, inv("The repeating set is wrong or dependent, `out` is too small, or an exact result is out of range.", "Check the set with `is_repeating_set`, and raise `out`.")],
        code=V + "\nrepeating = dim.default_repeating(variables, 3)\nprint(dim.pi_groups(variables, repeating, 1))"),
    "pi_value": dict(
        inputs=[("group",) + GP + ("one power for each value", "1 to 16 powers; denominators 1 or 2; each from -16 to 16"),
                ("values", "`Sequence[float]`", "the units the group expects", "one measured value for each power", "finite, greater than 0")],
        result="`float`: the value of the group (unit 1 when the powers cancel the units). `pi_value_f32` calculates in single precision.",
        errors=[inv("The powers break their limits, `values` has another length than `group`, or a value is not finite and positive.", "Fix the powers and the values."), NOV],
        code="from fractions import Fraction\n\nprint(dim.pi_value([1, Fraction(1, 2), -1], [8.0, 2.0, 4.0]))\nprint(dim.pi_value_f32([1, Fraction(1, 2), -1], [8.0, 2.0, 4.0]))"),
    "prototype_value": dict(
        inputs=[("group",) + GP + ("one power for each measurement", "1 to 16 powers; denominators 1 or 2; each from -16 to 16"),
                ("model", "`Sequence[float]`", "one coherent unit system", "the measurements of the model", "finite, greater than 0"),
                ("prototype", "`Sequence[float]`", "same units as `model`", "the measurements of the full-size system, with any positive placeholder at the unknown position", "finite, greater than 0"),
                ("unknown", "`int`", "none", "position of the unknown measurement (counting from 0)", "a valid position whose power is 1 or -1")],
        result="`float`: the unknown measurement of the full-size system, in the unit of that model entry. `prototype_value_f32` calculates in single precision.",
        errors=[inv("The group, model, prototype or `unknown` break their limits.", "Fix the argument that `error.name` names."), NOV],
        code="print(dim.prototype_value([1, -1], [1.0, 2.0], [3.0, 1.0], 0))\nprint(dim.prototype_value_f32([1, -1], [1.0, 2.0], [3.0, 1.0], 0))"),
    "format_dimension": dict(
        inputs=[("d", "`Sequence[int]`", "exponents of M, L, T, I, Θ, N, J", "the dimension to write", "7 integers"),
                ("buf", "`int`", "bytes", "the room for the text", "large enough for the complete text")],
        result="`str`: text such as `M L^-1 T^-2`. The text `1` means no units.",
        errors=[inv("`buf` is too small for the text (`error.name` is `buf`).", "Raise `buf`.")],
        code="print(dim.format_dimension((1, -1, -2, 0, 0, 0, 0), 32))"),
    "parse_dimension": dict(
        inputs=[("text", "`str`", "none", "the dimension as text", "`1` alone, or the symbols `M L T I Θ N J` with optional powers after `^`; `Theta` also means `Θ`; spaces, `*` or `·` separate symbols")],
        result="`tuple[int, ...]`: the 7 exponents. A symbol that occurs twice has its powers added.",
        errors=[inv("The text breaks the notation, or a power does not fit in a 32-bit integer.", "Write the text as the Inputs table says.")],
        code='print(dim.parse_dimension("M L^-1 T^-2"))'),
    "catalog": dict(inputs=[], result=None, errors=[],
                    code="numbers = dim.catalog()\nprint(len(numbers))\nprint(numbers[0].symbol, numbers[0].name)"),
    "find": dict(
        inputs=[("symbol", "`str`", "none", "the symbol of a named number, such as `Re`", "an exact catalog symbol; case and spaces count")],
        result=None,
        errors=[inv("The symbol is not in the catalog (`error.name` is `symbol`).", "Use a symbol from `catalog()`.")],
        code='number = dim.find("Re")\nprint(number.function, number.definition)\nprint(number.factors[0])'),
}
METHOD = {
    "rank": "Counts the independent rows with exact rational row reduction (Gauss-Jordan elimination).",
    "product_dimension": "Adds the dimension exponents, each multiplied by its power.",
    "nullspace_basis": "Reduces the matrix with exact fractions, then turns each free-column vector into whole numbers.",
    "default_repeating": "Picks the first independent variables with exact rational row reduction.",
    "repeating_by_preference": "Picks independent variables in your order with exact rational row reduction.",
    "is_repeating_set": "Checks the rank of the chosen variables with exact rational row reduction.",
    "pi_groups": "Solves for each group with exact rational row reduction.",
    "pi_value": "Multiplies the values raised to their powers, with a square root for half powers.",
    "prototype_value": "Sets the group value of the model equal to that of the prototype and solves for the unknown.",
    "format_dimension": "Writes the nonzero powers in the order M, L, T, I, Θ, N, J.",
    "parse_dimension": "Splits the text into symbols and powers, then adds the powers of equal symbols.",
    "catalog": "Returns a fixed table of definitions.",
    "find": "Looks the symbol up in the fixed table of definitions.",
}
CATALOG_RESULT = (
    "`tuple[Number, ...]`: 23 `Number` objects, one for each named number. A `Number` is a frozen dataclass with these fields:\n"
    "  - `symbol` (`str`): the short symbol, for example `Re`.\n"
    "  - `name` (`str`): the full name.\n"
    "  - `function` (`str`): the name of the function that calculates it.\n"
    "  - `definition` (`str`): the formula, for example `rho v l / mu`.\n"
    "  - `denominator` (`int`): the common denominator of the factor powers.\n"
    "  - `factors` (`tuple[Factor, ...]`): the quantities in the formula.\n"
    "  A `Factor` is a frozen dataclass with these fields:\n"
    "  - `dimension` (`tuple[int, ...]`): the 7 exponents of the factor.\n"
    "  - `exponent` (`int`): the power of the factor.\n"
    "  - `name` (`str`): the argument name, for example `rho`.")


def numeric_rows(name):
    params = re.findall(r"^- `(\w+)` \((.*?)\): (.*)$", field(name, "Inputs"), re.M)
    pynames = [p.split(":")[0] for p in re.search(r"\((.*)\)", sigs[name])[1].split(", ")]
    rows = []
    for (_, unit, rest), pn in zip(params, pynames, strict=True):
        meaning, _, limits = rest.partition("; ")
        rows.append((pn, "`float`", unit, meaning, limits.rstrip(".")))
    return rows


def table(rows):
    out = ["| Name | Type | Unit | Meaning | Limits |", "| --- | --- | --- | --- | --- |"]
    out += ["| `" + r[0] + "` | " + " | ".join(r[1:]) + " |" for r in rows]
    return "\n".join(out)


def block(code):
    printed = run("import pyrmathdimensional as dim\n" + code)
    return f"```python\nimport pyrmathdimensional as dim\n\n{code}\n```\n\nOutput:\n\n```text\n{printed}```"


body, index = [], []
for gname, names in groups:
    if not names:
        continue
    index.append(f"- **{gname}:** " + ", ".join(f"[`{n}`](#{n})" for n in names))
    for name in names:
        sp = special.get(name)
        lines = [f"### `{name}`", "", f"- **In plain words:** {cp.words(secs[name])}", "", f"- **Call:** `{sigs[name]}`"]
        if sp:
            rows, code, errs, result = sp["inputs"], sp["code"], sp["errors"], sp["result"]
            if name == "catalog":
                result = CATALOG_RESULT
            if name == "find":
                result = "`Number`: the definition of that named number. The fields of `Number` and `Factor` are in [`catalog`](#catalog)."
        else:
            rows = numeric_rows(name)
            args = ", ".join(str(v) for v in [2.0, 3.0, 4.0, 2.0, 5.0, 6.0][: len(rows)])
            code = f"print(dim.{name}({args}))\nprint(dim.{name}_f32({args}))"
            result = f"`float`: {field(name, 'Result').rstrip('.')}. `{name}_f32` calculates in single precision and also returns a `float`."
            errs = [inv("An input breaks its limit in the Inputs table. `error.name` is the argument name and `error.position` is its position.", "Give a value inside the limits."), NOV]
        lines.append("- **Inputs:**" + ("" if rows else " none."))
        if rows:
            lines += ["", table(rows), ""]
        lines.append(f"- **Result:** {result}")
        lines.append("- **Errors:**")
        if not errs:
            lines.append("  - None. This function raises no `DimensionalError`.")
        for cls, basecls, cause, fix in errs:
            lines.append(f"  - `{cls}` (also `{basecls}`): {cause} Correct it: {fix}")
        lines += ["- **Example:**", "", block(code), ""]
        if sp:
            method = METHOD[name]
        elif name in catalog:
            method = f"Calculates `{catalog[name].definition}` for the {catalog[name].name}, with scaled products that avoid overflow in the middle of the calculation."
        else:
            method = field(name, "Method")
        lines.append(f"- **Method:** {method}")
        body.append("\n".join(lines))

quick1 = '''# Density (kg/m^3), speed (m/s), length (m), viscosity (Pa s).
print(dim.reynolds(2.0, 3.0, 4.0, 2.0))

# Exponents of M, L, T, I, Θ, N, J for the same four variables.
variables = [dim.parse_dimension(text) for text in ("M L^-3", "L T^-1", "L", "M L^-1 T^-1")]
repeating = dim.default_repeating(variables, 3)
group = dim.pi_groups(variables, repeating, 1)[0]
print([str(exponent) for exponent in group])'''
quick2 = '''try:
    dim.reynolds(2.0, 3.0, 4.0, 0.0)
except dim.InvalidInputError as error:
    print(error.name, error.reason)'''
err = '''try:
    dim.reynolds(2.0, 3.0, 4.0, 0.0)
except dim.DimensionalError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.status, error.kind, error.kind_name)
    print(error.name, error.reason, error.position)'''

page = f'''# pyrmathdimensional

{cp.LANGUAGES}

This library helps you compare measurements in a calculation.
It finds combinations that give the same answer when you change the units.
For example, you can compare flow in a small test pipe with flow in a larger pipe.
You supply measurements such as speed, pipe width and the fluid's resistance to flow.
The library gives you numbers that help you compare the two flows.
Engineers, scientists and students can use it in their own programs.

`pyrmathdimensional` is the Python package of the library.
It calculates named dimensionless numbers, for example Reynolds, Prandtl and Nusselt.
A dimensionless number has no unit, so it stays the same when you change the unit system.
It also finds Buckingham pi (π) groups.
A pi group is a combination of measurements whose units cancel.
You need no knowledge of Rust.

## Install

```sh
pip install pyrmathdimensional
```

Import the package with this line:

```python
import pyrmathdimensional as dim
```

The package needs Python 3.11 or later.
A wheel (a ready-to-install package file) has no runtime dependency.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux 2.28)
- macOS x86_64 and arm64 (11.0 or later)
- Windows AMD64

To build the package from a checkout, read the [Python document]({base}docs/python.md).

## Quick start

This program gets a Reynolds number and one pi group.
The numbers are test numbers, not material property data.
The library does not convert units, so use one coherent unit system, for example SI.

{block(quick1)}

This program shows an error.
The viscosity must be greater than 0, so the call raises `InvalidInputError`.

{block(quick2)}

## Functions

Each function has a section below.
Each numeric function also has a form with the suffix `_f32`, for example `reynolds_f32`.
The `_f32` form has the same inputs and calculates in single precision.
The package does not supply property data or correlations.

''' + "\n".join(index) + "\n\n" + "\n\n".join(body) + f'''

## Errors

Calculation errors are subclasses of `DimensionalError`:

- `InvalidInputError` is also a `ValueError`. An input breaks its limits. NaN and infinity are invalid inputs.
- `NoValueError` is also an `ArithmeticError`. The result does not fit the number type.
- `NullPointerError`, `PanicError` and `UnknownError` report the other error kinds of the library. You do not expect them in normal use.
- `LibraryNotFoundError` tells that the package found no native library. Reinstall the package.

Catch `DimensionalError` to handle every calculation error.
Each exception has these attributes:

- `status`: the numeric status code.
- `kind`: the kind, an `ErrorKind` value. `ErrorKind` is an `IntEnum`.
- `kind_name`: the name of the kind, as text.
- `name`: the name of the argument that caused the error.
- `reason`: a sentence that tells the cause.
- `position`: the position of the argument, counting from 0. It can be `None`.

{block(err)}

## Number types

- Numeric arguments accept real numbers, for example `int`, `float`, `Fraction` and `Decimal`.
- Text is not a number. A numeric function does not accept it.
- A numeric result is a `float`. The `_f32` functions calculate in single precision.
- `pi_groups` gives rows of `fractions.Fraction`.
- Matrix functions accept 1 to 16 variables.
- Each base exponent has a magnitude of at most 16.

## Accuracy

The [validation report]({base}docs/validation-report.json) compares the results of the library with reference values that were calculated in a different way.
It covers a part of the numeric functions, not all of them.
The largest reported error is 0.8936 for `f64` and 1.022 for `f32`.
The error unit is `eps * |reference| + tiny`. Here `eps` is the smallest relative step of the number type.
These are measured errors on test rows, not general guarantees of relative error.
Exact results compare without rounding.
Read the [Python document]({base}docs/python.md) for more data.

## Release notes

**Unreleased** (in this repository, not yet on PyPI)

- More functions compare reaction with transport, curved-pipe flow, rotation, magnetic effects, boiling and melting.
- You can choose repeating variables by preference, check a chosen set, calculate a pi group value and match a measurement between a model and a prototype.
- This page explains each function in plain words and gives its input limits.

**0.1.1** (2026-12-11, PyPI)

- The PyPI package `pyrmathdimensional` makes the library available to Python.
- The package reports invalid inputs with typed errors.

Read the [full change log]({base}CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dimensional/issues).

{cp.FOOTER}
'''
open("python/README.md", "w", encoding="utf-8").write(page)
