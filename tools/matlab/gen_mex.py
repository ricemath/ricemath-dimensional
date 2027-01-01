"""Generate MEX bindings from the C header, including slices and caller buffers."""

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
            code += [f"static {name} unpack_at_{name}(const mxArray *value, mwIndex i) {{",
                     f"{name} out;"]
            for kind, field, count in fields:
                code += [f'const mxArray *{field} = mxGetField(value, i, "{field}");',
                         f"require_value({field}, mx{CLASSES[kind]}_CLASS, {count or 1});",
                         f"memcpy(&out.{field}, mxGetData({field}), sizeof(out.{field}));"]
            code += ["return out; }"]
            code += [f"static {name} unpack_{name}(const mxArray *value) {{",
                     "require_struct(value);", f"return unpack_at_{name}(value, 0); }}"]
    return code


def buffer_converters() -> list[str]:
    """Pack rational rows and the fixed-layout echelon result without narrowing."""
    return [
        "static mxArray *pack_rationals(const rm_dimensional_rational *rows, size_t n) {",
        'const char *fields[] = {"num", "den"};',
        "mxArray *out = mxCreateStructMatrix((mwSize)n, 1, 2, fields);",
        "for (mwIndex i = 0; i < (mwIndex)n; ++i) {",
        "mxArray *item = pack_rm_dimensional_rational(&rows[i]);",
        "for (int j = 0; j < 2; ++j) {",
        "mxSetField(out, i, fields[j], mxDuplicateArray(mxGetField(item, 0, fields[j]))); }",
        "mxDestroyArray(item); } return out; }",
        "static mxArray *pack_rm_dimensional_echelon(const rm_dimensional_echelon *e) {",
        'const char *fields[] = {"entries", "pivots", "rank", "variables"};',
        "mxArray *out = mxCreateStructMatrix(1, 1, 4, fields);",
        "mxArray *entries = mxCreateCellMatrix(RM_DIMENSIONAL_BASE_COUNT, 1);",
        "for (mwIndex i = 0; i < RM_DIMENSIONAL_BASE_COUNT; ++i) {",
        "mxSetCell(entries, i, pack_rationals(e->entries[i], RM_DIMENSIONAL_MAX_VARIABLES)); }",
        'mxSetField(out, 0, "entries", entries);',
        "mxArray *pivots = mxCreateNumericMatrix(RM_DIMENSIONAL_BASE_COUNT, 1,",
        "mxINT32_CLASS, mxREAL);",
        "memcpy(mxGetData(pivots), e->pivots, sizeof(e->pivots));",
        'mxSetField(out, 0, "pivots", pivots);',
        "for (int i = 2; i < 4; ++i) {",
        "mxArray *value = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);",
        "const int32_t number = i == 2 ? e->rank : e->variables;",
        "memcpy(mxGetData(value), &number, sizeof(number));",
        "mxSetField(out, 0, fields[i], value); } return out; }",
    ]


def slice_input(kind: str, field: str, index: int) -> list[str]:
    """Copy one vector to aligned C storage, including a non-null empty slice."""
    code = [f"size_t {field}_len = vector_length(args[{index}]);"]
    if kind == "char":
        return [*code, f"require_value(args[{index}], mxCHAR_CLASS, 0);",
                f"for (mwIndex i = 0; i < (mwIndex){field}_len; ++i) {{",
                f"if (mxGetChars(args[{index}])[i] == 0) {{",
                'mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Embedded null"); } }',
                f"char *{field} = mxArrayToString(args[{index}]);",
                f"if ({field} == NULL) {{",
                'mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input", "Invalid text"); }',
                f"{field}_len = strlen({field});"]
    cls = "STRUCT" if kind.startswith("rm_") else CLASSES[kind]
    code += [f"require_value(args[{index}], mx{cls}_CLASS, 0);",
             f"{kind} *{field} = mxCalloc({field}_len + 1, sizeof({kind}));",
             f"for (mwIndex i = 0; i < (mwIndex){field}_len; ++i) {{"]
    if cls == "STRUCT":
        code += [f"{field}[i] = unpack_at_{kind}(args[{index}], i);"]
    elif kind == "size_t":
        code += [f"{field}[i] = read_size(args[{index}], i);"]
    else:
        code += [f"read_element(&{field}[i], args[{index}], (size_t)i, sizeof({kind}));"]
    return [*code, "}"]


def slice_binding(name: str, params: str) -> tuple[list[str], list[str]]:
    """Emit slice arguments and bounded caller buffers using the header layout."""
    before, after = re.split(r", (?=[^,]*\*\(?out\b)", params, maxsplit=1)
    inputs, calls, code, owned = [], [], [], []
    for part in before.split(", "):
        match = re.fullmatch(r"(const )?(\w+) (\*?)(\w+)", part)
        if match is None:
            raise ValueError(part)
        _, kind, pointer, field = match.groups()
        if field.endswith("_len"):
            calls.append(field)
            continue
        index = len(inputs)
        inputs.append(field)
        if pointer and f"{field}_len" in before:
            code += slice_input(kind, field, index)
            owned.append(field)
            calls.append(field)
        elif pointer:
            code += [f"{kind} {field} = unpack_{kind}(args[{index}]);"]
            calls.append(f"&{field}")
        else:
            code += [f"require_value(args[{index}], mx{CLASSES[kind]}_CLASS, 1);",
                     f"{kind} {field} = read_size(args[{index}], 0);"]
            calls.append(field)
    kind = after.split()[0]
    rows = "(*out)" in after
    buffered = "out_len" in after
    if buffered:
        width = "[RM_DIMENSIONAL_MAX_VARIABLES]" if rows else ""
        code += [f"{kind} result[RM_DIMENSIONAL_MAX_VARIABLES]{width};", "size_t written;"]
        calls += ["result", "RM_DIMENSIONAL_MAX_VARIABLES", "&written"]
    else:
        code += [f"{kind} result;"]
        calls.append("&result")
    code += ["rm_dimensional_error_detail detail;",
             f"int32_t status = rm_dimensional_{name}({', '.join([*calls, '&detail'])});"]
    code += [f"mxFree({field});" for field in owned]
    code += [("if (check_status(status, &detail, fault)) {"
             " return mxCreateDoubleMatrix(0, 0, mxREAL); }")]
    code += slice_result(kind, rows=rows, buffered=buffered)
    return [f"static mxArray *call_{name}(int nrhs, const mxArray *args[], mxArray **fault) {{",
            f"require_count(nrhs, {len(inputs)});", *code, "return out; }"], inputs


def slice_result(kind: str, *, rows: bool, buffered: bool) -> list[str]:
    """Return only the written buffer entries as a column vector."""
    if rows and kind == "rm_dimensional_rational":
        return ['const char *fields[] = {"num", "den"};',
                 "mxArray *out = mxCreateStructMatrix(",
                 "(mwSize)(written * RM_DIMENSIONAL_MAX_VARIABLES), 1, 2, fields);",
                 "for (mwIndex i = 0; i < (mwIndex)written; ++i) {",
                 "for (mwIndex j = 0; j < RM_DIMENSIONAL_MAX_VARIABLES; ++j) {",
                 "mxArray *item = pack_rm_dimensional_rational(&result[i][j]);",
                 "for (int k = 0; k < 2; ++k) {",
                 "mxSetField(out, i * RM_DIMENSIONAL_MAX_VARIABLES + j, fields[k],",
                 "mxDuplicateArray(mxGetField(item, 0, fields[k]))); } mxDestroyArray(item); } }"]
    if kind.startswith("rm_"):
        return [f"mxArray *out = pack_{kind}(&result);"]
    count = "written * RM_DIMENSIONAL_MAX_VARIABLES" if rows else (
        "written" if buffered else "1")
    code = [f"mxArray *out = mxCreateNumericMatrix((mwSize)({count}), 1,",
            f"mx{CLASSES[kind]}_CLASS, mxREAL);"]
    if kind == "size_t":
        code += [f"for (mwIndex i = 0; i < (mwIndex)({count}); ++i) {{",
                 "uint64_t value = " + ("result[i];" if buffered else "result;"),
                 "memcpy((char *)mxGetData(out) + (size_t)i * sizeof(value),",
                 "&value, sizeof(value)); }"]
    else:
        code += [f"memcpy(mxGetData(out), &result, ({count}) * sizeof({kind}));"]
    return code


def format_binding() -> tuple[list[str], list[str]]:
    """Use the documented maximum text buffer and return a character column."""
    return [("static mxArray *call_format_dimension(int nrhs, const mxArray *args[],"
            " mxArray **fault) {"),
            "if (nrhs != 1 && nrhs != 2) { require_count(nrhs, 1); }",
            "size_t capacity = RM_DIMENSIONAL_TEXT_SIZE;",
            "if (nrhs == 2) { require_value(args[1], mxUINT64_CLASS, 1);",
            "size_t requested = read_size(args[1], 0);",
            "if (requested < capacity) { capacity = requested; } }",
            "rm_dimensional_dimension d = unpack_rm_dimensional_dimension(args[0]);",
            "char buf[RM_DIMENSIONAL_TEXT_SIZE]; size_t written;",
            "rm_dimensional_error_detail detail;",
            "if (check_status(rm_dimensional_format_dimension(&d, buf, capacity,",
            "&written, &detail), &detail, fault)) { return mxCreateDoubleMatrix(0, 0, mxREAL); }",
            "mxArray *out = mxCreateString(buf);",
            "mxSetM(out, (mwSize)written); mxSetN(out, 1); return out; }"], ["d"]


def binding(name: str, params: str) -> tuple[list[str], list[str]]:
    """Emit one typed adapter with a shared element loop."""
    args = [re.fullmatch(r"(const )?(\w+) (\*?)(\w+)", p.strip())
            for p in params.split(",")][:-2]
    out_kind = params.split(",")[-2].strip().split()[0]
    floating = out_kind in {"double", "float"}
    code = [f"static mxArray *call_{name}(int nrhs, const mxArray *args[], mxArray **fault) {{",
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
             ("if (check_status(rm_dimensional_" + name + "(" +
              ", ".join([*calls, "&result", "&detail"]) + "), &detail, fault)) {"
              " if (out != NULL) { mxDestroyArray(out); }"
              " return mxCreateDoubleMatrix(0, 0, mxREAL); }")]
    code += (["memcpy((char *)mxGetData(out) + i * sizeof(result), &result, sizeof(result));"]
             if floating else [f"out = pack_{out_kind}(&result);"])
    return [*code, "}", "return out; }"], inputs


def measured_bindings(header: str) -> tuple[list[str], list[str]]:
    """Emit one measured adapter per propagate twin and the names it serves."""
    names = []
    code = []
    for name, params in re.findall(r"int32_t rm_dimensional_(\w+)_u\(([^;]+)\);", header):
        if name.endswith("_f32"):
            continue
        count = len(re.findall(r"rm_measured \w+", params))
        names.append(name)
        code += [(f"static mxArray *call_{name}_u(int nrhs, const mxArray *args[],"
                  " mxArray **fault) {"),
                 f"require_count(nrhs, {count});",
                 f"double value[{count}]; double deviation[{count}]; double grad[{count}];",
                 (f"for (int i = 0; i < {count}; ++i) {{"
                  " read_measured(args[i], &value[i], &deviation[i]); }"),
                 "double result; double spread; int32_t note;",
                 "rm_dimensional_error_detail detail;",
                 (f"int32_t status = rm_dimensional_{name}_propagate(value, deviation, NULL,"
                  " &result, &spread, &note, grad, &detail);"),
                 ("if (check_status(status, &detail, fault)) {"
                  " return mxCreateDoubleMatrix(0, 0, mxREAL); }"),
                 f"return pack_measured(result, spread, note, grad, {count}); }}"]
    return code, names


def generate() -> tuple[dict[Path, str], list[str], list[str]]:
    """Return every generated artifact and both public name lists."""
    header = (ROOT / "capi/include/ricemath_dimensional.h").read_text()
    types = structures(header)
    code = converters(types) + buffer_converters()
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    names, skipped = [], []
    measured_code, measured_names = measured_bindings(
        (ROOT / "capi/include/ricemath_dimensional_uncertain.h").read_text())
    code += measured_code
    for name, params in re.findall(r"int32_t rm_dimensional_(\w+)\(([^;]+)\);", header):
        if name.endswith(("_ratio", "_i64", "_batch")):
            continue  # The forms of this language come with its own task.
        if name.endswith("_f32") or name == "error_kind":
            continue
        make_binding = slice_binding if "_len" in params else binding
        adapter, inputs = (format_binding() if name == "format_dimension"
                           else make_binding(name, params))
        code += adapter
        if "double" in params:
            single = params.replace("double", "float")
            code += make_binding(name + "_f32", single)[0]
        names.append(name)
        usage = ", ".join(inputs)
        files[DEST / f"+ricemath/+dimensional/{name}.m"] = (
            f"function varargout = {name}(varargin)\n% {name.upper()} Call the C {name} function.\n"
            f"% Usage: out = ricemath.dimensional.{name}({usage})\n"
            "% Inputs: coherent SI units for physical values; exact structs use C field names.\n"
            "% Output: numeric, text or struct; caller buffers are columns in C row order.\n"
            "% Errors: ricemath:dimensional:<kind>, with C field and reason.\n" + COPYRIGHT +
            f"    [varargout{{1:nargout}}] = ricemath_dimensional_call('{name}',"
            " varargin{:});\nend\n")
    names.append("catalog_len")
    code += ["static mxArray *call_catalog_len(int nrhs, const mxArray *args[], mxArray **fault) {",
             "require_count(nrhs, 0);", "(void)args;", "(void)fault;",
             "uint64_t result = (uint64_t)rm_dimensional_catalog_len();",
             "mxArray *out = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);",
             "memcpy(mxGetData(out), &result, sizeof(result));", "return out; }"]
    files[DEST / "+ricemath/+dimensional/catalog_len.m"] = (
        "function varargout = catalog_len(varargin)\n"
        "% CATALOG_LEN Return the number of entries in the C catalog.\n"
        "% Usage: count = ricemath.dimensional.catalog_len(); no inputs.\n"
        "% Output: uint64 scalar; the optional second output is empty.\n" + COPYRIGHT +
        "    [varargout{1:nargout}] = ricemath_dimensional_call('catalog_len',"
        " varargin{:});\nend\n")
    code += ["static const char *function_names[] = {" +
             ",".join(f'"{n}"' for n in [*names, "version"]) + "};",
             ("static mxArray *dispatch(const char *name, int nrhs, const mxArray *args[],"
             " mxArray **fault) {")]
    for name in names:
        code += [f'if (strcmp(name, "{name}") == 0) {{ return call_{name}(nrhs, args, fault); }}']
        if f"call_{name}_f32(" in "\n".join(code):
            code += [(f'if (strcmp(name, "{name}_f32") == 0) {{'
                      f" return call_{name}_f32(nrhs, args, fault); }}")]
    for name in measured_names:
        code += [(f'if (strcmp(name, "{name}_u") == 0) {{'
                  f" return call_{name}_u(nrhs, args, fault); }}")]
    code += [('mexErrMsgIdAndTxt("ricemath:dimensional:invalid_input",'
              ' "Unknown function: %s", name);'),
             "return NULL; }"]
    files[DEST / "ricemath_dimensional_measured.m"] = (
        "function names = ricemath_dimensional_measured()\n"
        "% RICEMATH_DIMENSIONAL_MEASURED Names of the functions that accept measured inputs.\n"
        + COPYRIGHT + "    names = {" + ", ".join(f"'{n}'" for n in measured_names) +
        "};\nend\n")
    files[DEST / "ricemath_dimensional_mex_table.h"] ="\n".join(code) + "\n"
    files[DEST / "+ricemath/+dimensional/version.m"] = (
        "function [out, err] = version()\n% VERSION Return the C library version.\n"
        "% Usage: out = ricemath.dimensional.version(); no inputs or errors.\n"
        "% Output: version string.\n" + COPYRIGHT +
        "    [out, err] = ricemath_dimensional_mex('version');\nend\n")
    return files, [*names, "version"], skipped


def main() -> int:
    """Write generated files, check drift, or print supported and skipped names."""
    files, names, skipped = generate()
    if "--list" in sys.argv or "--list-skipped" in sys.argv:
        output = skipped if "--list-skipped" in sys.argv else names
        if output:
            print("\n".join(output))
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
