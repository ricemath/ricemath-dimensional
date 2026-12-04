"""Generate scalar MEX bindings from the C header; defer slices and caller buffers."""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"
CLASSES = {"double": "DOUBLE", "float": "SINGLE", "int32_t": "INT32",
           "int64_t": "INT64", "size_t": "UINT64"}


def structures(header: str) -> dict[str, list[tuple[str, str, str]]]:
    """Read the header's flat struct declarations."""
    return {name: re.findall(r"(\w+) (\w+)(?:\[([^]]+)\])?;", body)
            for name, body in re.findall(r"typedef struct (\w+) \{([^}]+)\}", header)
            if name in {"rm_dimensional_dimension", "rm_dimensional_rational",
                        "rm_dimensional_factor", "rm_dimensional_number"}}


def converters(types: dict[str, list[tuple[str, str, str]]]) -> list[str]:
    """Emit lossless struct output and scalar struct input conversions."""
    code = []
    for name, fields in types.items():
        code += [f"static mxArray *pack_{name}(const {name} *value) {{",
                 "const char *names[] = {" + ",".join(f'"{f}"' for _, f, _ in fields) + "};",
                 f"mxArray *out = mxCreateStructMatrix(1, 1, {len(fields)}, names);"]
        for kind, field, count in fields:
            if kind == "char":
                expr = f"mxCreateString(value->{field})"
            elif kind in types and not count:
                expr = f"pack_{kind}(&value->{field})"
            elif kind in types:
                code += [f"mxArray *{field} = mxCreateCellMatrix(1, {count or 1});",
                         f"for (mwIndex i = 0; i < {count or 1}; ++i) {{",
                         f"mxSetCell({field}, i, pack_{kind}(&value->{field}" +
                         ("[i]" if count else "") + ")); }"]
                expr = field
            else:
                code += [(f"mxArray *{field} = mxCreateNumericMatrix(1, {count or 1}, "
                         f"mx{CLASSES[kind]}_CLASS, mxREAL);"),
                         f"memcpy(mxGetData({field}), &value->{field}, sizeof(value->{field}));"]
                expr = field
            code += [f'mxSetField(out, 0, "{field}", {expr});']
        code += ["return out; }"]
        if name.endswith(("dimension", "rational")):
            code += [f"static {name} unpack_{name}(const mxArray *value) {{",
                     f"{name} out;", "require_struct(value);"]
            for kind, field, count in fields:
                code += [f'const mxArray *{field} = mxGetField(value, 0, "{field}");',
                         f"require_value({field}, mx{CLASSES[kind]}_CLASS, {count or 1});",
                         f"memcpy(&out.{field}, mxGetData({field}), sizeof(out.{field}));"]
            code += ["return out; }"]
    return code


def binding(name: str, params: str) -> tuple[list[str], list[str]]:
    """Emit one typed adapter with a shared element loop."""
    args = [re.fullmatch(r"(const )?(\w+) (\*?)(\w+)", p.strip())
            for p in params.split(",")][:-2]
    out_kind = params.split(",")[-2].strip().split()[0]
    floating = out_kind in {"double", "float"}
    code = [f"static mxArray *call_{name}(int nrhs, const mxArray *args[]) {{",
            f"require_count(nrhs, {len(args)});", "size_t count = 1;"]
    calls = []
    inputs = []
    for index, arg in enumerate(args):
        if arg is None:
            raise ValueError(params)
        _, kind, pointer, field = arg.groups()
        inputs.append(field)
        if pointer:
            code += [f"{kind} {field} = unpack_{kind}(args[{index}]);"]
            calls.append(f"&{field}")
        else:
            code += [(f"require_value(args[{index}], mx{CLASSES[kind]}_CLASS, "
                      f"{0 if floating else 1});"),
                     f"count = array_count(count, args[{index}]);"]
            calls.append(field)
    code += ["mxArray *out = " + (f"array_output(nrhs, args, mx{CLASSES[out_kind]}_CLASS);"
                                   if floating else "NULL;"),
             "for (size_t i = 0; i < count; ++i) {"]
    for index, arg in enumerate(args):
        _, kind, pointer, field = arg.groups()
        if not pointer:
            code += [f"{kind} {field};",
                     f"read_element(&{field}, args[{index}], i, sizeof({field}));"]
    code += [f"{out_kind} result;", "rm_dimensional_error_detail detail;",
             ("check_status(rm_dimensional_" + name + "(" +
              ", ".join([*calls, "&result", "&detail"]) + "), &detail);")]
    code += (["memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));"]
             if floating else [f"out = pack_{out_kind}(&result);"])
    return [*code, "}", "return out; }"], inputs


def generate() -> tuple[dict[Path, str], list[str], list[str]]:
    """Return every generated artifact and both public name lists."""
    header = (ROOT / "capi/include/ricemath_dimensional.h").read_text()
    types = structures(header)
    code = converters(types)
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    names, skipped = [], []
    for name, params in re.findall(r"int32_t rm_dimensional_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name == "error_kind":
            continue
        if "_len" in params or "char " in params or "(*" in params:
            skipped.append(name)
            continue
        adapter, inputs = binding(name, params)
        code += adapter
        if params.startswith("double "):
            single = params.replace("double", "float")
            code += binding(name + "_f32", single)[0]
        names.append(name)
        usage = ", ".join(inputs)
        files[DEST / f"+ricemath/+dimensional/{name}.m"] = (
            f"function out = {name}(varargin)\n% {name.upper()} Call the C {name} function.\n"
            f"% Usage: out = ricemath.dimensional.{name}({usage})\n"
            "% Inputs: coherent SI units for physical values; exact structs use C field names.\n"
            "% Output: dimensionless real array or a struct with C field names.\n"
            "% Errors: ricemath:dimensional:<kind>, with C field and reason.\n" + COPYRIGHT +
            f"    out = ricemath_dimensional_call('{name}', varargin{{:}});\nend\n")
    code += ["static const char *function_names[] = {" +
             ",".join(f'"{n}"' for n in [*names, "version"]) + "};",
             "static mxArray *dispatch(const char *name, int nrhs, const mxArray *args[]) {"]
    for name in names:
        code += [f'if (strcmp(name, "{name}") == 0) {{ return call_{name}(nrhs, args); }}']
        if f"call_{name}_f32(" in "\n".join(code):
            code += [(f'if (strcmp(name, "{name}_f32") == 0) {{'
                      f" return call_{name}_f32(nrhs, args); }}")]
    code += [('mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input",'
              ' "Unknown function: %s", name);'),
             "return NULL; }"]
    files[DEST / "ricemath_dimensional_mex_table.h"] = "\n".join(code) + "\n"
    files[DEST / "+ricemath/+dimensional/version.m"] = (
        "function out = version()\n% VERSION Return the C library version.\n"
        "% Usage: out = ricemath.dimensional.version(); no inputs or errors.\n"
        "% Output: version string.\n" + COPYRIGHT +
        "    out = ricemath_dimensional_mex('version');\nend\n")
    return files, [*names, "version"], skipped


def main() -> int:
    """Write generated files, check drift, or print supported and skipped names."""
    files, names, skipped = generate()
    if "--list" in sys.argv or "--list-skipped" in sys.argv:
        print("\n".join(skipped if "--list-skipped" in sys.argv else names))
        return 0
    stale = set(DEST.rglob("*")) - set(files) if DEST.exists() else set()
    for path in sorted(set(files) | {p for p in stale if p.is_file()}):
        expected = files.get(path, "")
        actual = path.read_text() if path.exists() else ""
        if "--check" in sys.argv:
            if actual != expected or path not in files:
                print("".join(difflib.unified_diff(
                    actual.splitlines(keepends=True), expected.splitlines(keepends=True),
                                                 fromfile=str(path), tofile="generated")))
                return 1
        else:
            if path not in files:
                raise ValueError(path)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
