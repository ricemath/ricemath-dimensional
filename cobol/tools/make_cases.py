"""Write the case file that the COBOL replay test reads, from tests/fixtures and the C header.

Usage: python3 -I cobol/tools/make_cases.py f64|f32 OUTPUT
Each output line holds blank-separated words: function name, expected status code, argument
count, each argument as hexadecimal bytes, expected value as hexadecimal bytes, k as a decimal.
The bytes are the little-endian IEEE form, so the COBOL test gets the exact fixture numbers.
"""

import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def signatures() -> dict[str, list[str]]:
    """Read the parameter names of each scalar function from the C header."""
    text = (ROOT / "capi/include/ricemath_dimensional.h").read_text(encoding="utf-8")
    result = {}
    for name, params in re.findall(r"int32_t rm_dimensional_(\w+?)\(([^)]*)\);", text):
        if name.endswith("_f32"):
            continue
        parts = [p.strip() for p in params.split(",")]
        if parts and parts[0].startswith("double ") and parts[-2].startswith("double *"):
            result[name] = [p.split()[-1] for p in parts[:-2]]
    return result


def hexbytes(text: str, fmt: str) -> str:
    """Return the little-endian bytes of a number as hexadecimal digits."""
    return struct.pack(fmt, float(text)).hex()


def main() -> int:
    """Convert the fixture rows of the chosen type."""
    kind, target = sys.argv[1], Path(sys.argv[2])
    fmt, name = ("<d", "values.tsv") if kind == "f64" else ("<f", "values_f32.tsv")
    names = signatures()
    lines = []
    for row in (ROOT / "tests/fixtures" / name).read_text(encoding="utf-8").splitlines():
        if row.startswith("#") or row.startswith("function\t"):
            continue
        function, args, error, expected, _scale, k = row.split("\t")[:6]
        if function not in names:
            continue
        values = args.split(",")
        if error == "-":
            code, want, factor = "0", hexbytes(expected, fmt), k
        elif error == "NoValue":
            code, want, factor = "2", "0" * 16, "0"
        else:
            code = str(1 + 256 * (names[function].index(error.split(":")[1]) + 1))
            want, factor = "0" * 16, "0"
        words = [function, code, str(len(values))]
        words += [hexbytes(v, fmt) for v in values] + [want, factor]
        lines.append(" ".join(words))
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines)} cases for {kind}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
