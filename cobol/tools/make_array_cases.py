"""Write the case file of the COBOL array test from the reference files of tests/.

Usage: python3 -I cobol/tools/make_array_cases.py OUTPUT
Functions: pi_value, prototype_value (tests/data/similarity.tsv), product_dimension
(tests/fixtures/exact.tsv) and repeating_by_preference (tests/data/repeating.tsv).
Each output line holds blank-separated words: function, error kind (0 none, 1 invalid input,
2 no value), field name or "-", then the arguments, then the expected result, then k.
A real number is written as 16 hexadecimal digits (little-endian IEEE bytes); an integer
is decimal. A group exponent of the similarity file is a numerator over 2. Rows whose argument count does not fit the C call are left out.
"""

import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def rows(path: str, names: set[str]) -> list[list[str]]:
    """Return the fields of the data rows of the given functions."""
    result = []
    for row in (ROOT / path).read_text(encoding="utf-8").splitlines():
        fields = row.split("\t")
        if row.startswith(("#", "function\t")) or fields[0] not in names:
            continue
        result.append(fields)
    return result


def hexd(text: str) -> str:
    """Return the little-endian bytes of a float64 as hexadecimal digits."""
    return struct.pack("<d", float(text)).hex()


def integers(parts: list[str]) -> list[str] | None:
    """Return the parts when all are decimal integers, else None."""
    return parts if all(p.lstrip("-").isdigit() for p in parts) else None


def head(function: str, error: str) -> list[str]:
    """Return the first three words of a case line."""
    if error == "-":
        return [function, "0", "-"]
    if error == "NoValue":
        return [function, "2", "-"]
    return [function, "1", error.split(":")[1]]


def similarity(lines: list[str]) -> None:
    """Add pi_value and prototype_value cases."""
    for f in rows("tests/data/similarity.tsv", {"pi_value", "prototype_value"}):
        parts = f[1].split(",")
        n = int(parts[0])
        extra = 2 if f[0] == "pi_value" else 3
        if len(parts) != 1 + extra * n + (f[0] == "prototype_value"):
            continue
        words = head(f[0], f[2])
        group = integers(parts[1 : 1 + n])
        if group is None:
            continue
        reals = [hexd(p) for p in parts[1 + n : 1 + extra * n]]
        tail = parts[1 + extra * n :]
        want = hexd(f[3]) if f[2] == "-" else "0" * 16
        k = f[5] if f[2] == "-" else "0"
        lines.append(" ".join(words + [str(n)] + group + reals + tail + [want, k]))


def exact(lines: list[str]) -> None:
    """Add product_dimension cases."""
    for f in rows("tests/fixtures/exact.tsv", {"product_dimension"}):
        parts = f[1].split(",")
        n = int(parts[0])
        if integers(parts) is None or len(parts) < 1 + 7 * n:
            continue
        rest = parts[1 + 7 * n :]
        want = f[3].split(",") if f[2] == "-" else ["0"] * 7
        if f[2] == "-" and len(want) != 7:
            continue
        lines.append(" ".join(head(f[0], f[2]) + [parts[0], str(len(rest))] + parts[1:] + want))


def repeating(lines: list[str]) -> None:
    """Add repeating_by_preference cases."""
    for f in rows("tests/data/repeating.tsv", {"repeating_by_preference"}):
        parts = f[1].split(",")
        n = int(parts[0])
        if integers(parts) is None or len(parts) != 2 + 8 * n:
            continue
        want = f[3].split(",") if f[2] == "-" else ["0"]
        lines.append(" ".join(head(f[0], f[2]) + [parts[0]] + parts[1:] + want))


def main() -> int:
    """Write the case file."""
    lines: list[str] = []
    similarity(lines)
    exact(lines)
    repeating(lines)
    Path(sys.argv[1]).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines)} array cases")
    return 0


if __name__ == "__main__":
    sys.exit(main())
