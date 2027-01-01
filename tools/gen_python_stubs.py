"""Write the plain-first uncertain overloads of python/pyrmathdimensional/__init__.pyi.

Usage: python3 -I tools/gen_python_stubs.py [--check]

Each scalar function `def f(a: float, ...) -> float` keeps its plain overload first; an
overload that takes `float | _Measured` and returns `_Num` follows it. The run is
idempotent. `--check` exits 1 when the file differs from the generated text.
"""

import re
import sys
from pathlib import Path

STUB = Path(__file__).resolve().parents[1] / "python/pyrmathdimensional/__init__.pyi"
PLAIN = re.compile(r"^def (\w+)\(((?:\w+: float(?:, )?)+)\) -> float: \.\.\.$")
HEADER = "from typing import Protocol, TypeAlias, overload"
PROTOCOL = """
class _Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_Num: TypeAlias = float | _Measured
"""

IMPORTS = """from ._uncertain import BadCorrelationError as BadCorrelationError
from ._uncertain import BadStdDevError as BadStdDevError
from ._uncertain import BindingError as BindingError
from ._uncertain import NearLimitWarning as NearLimitWarning
from ._uncertain import UnavailableOutputError as UnavailableOutputError
from ._uncertain import UncertainResult as UncertainResult
"""


def batch_stubs() -> list[str]:
    """Return the four buffer signatures shared with the C batch interface."""
    out: list[str] = []
    for name, params in (
        ("reynolds", "rho v length mu"),
        ("mach", "v c"),
        ("prandtl", "cp mu k"),
        ("nusselt", "h length k"),
    ):
        arguments = ", ".join(f"{p}: object" for p in params.split())
        result = "tuple[array[float], tuple[int, DimensionalError] | None]"
        out.append(f"def {name}_batch(\n    {arguments}\n) -> {result}: ...")
    return out


def generate(text: str) -> str:
    """Return the stub text with the overload pairs."""
    text = re.sub(
        r"^def (?:reynolds|mach|prandtl|nusselt)_batch\([\s\S]*?\.\.\.\n",
        "",
        text,
        flags=re.MULTILINE,
    )
    head, marker, forms = text.partition("# Begin generated number forms.\n")
    lines = [
        line
        for line in head.splitlines()
        if not line.startswith("@overload")
        and "_Num" not in line
        and not line.startswith("from ._uncertain")
    ]
    out: list[str] = []
    skip = False
    for line in lines:
        if line.startswith("from typing import"):
            out.append(HEADER)
        elif line.startswith("from ._native import"):
            out += [line, *IMPORTS.splitlines()]
        elif line.startswith("class ") or skip:
            skip = not line.startswith("__version__")
            if not skip:
                out.append(line)
        elif (found := PLAIN.match(line)) and "_Measured" not in line:
            name, params = found.groups()
            wide = re.sub(r": float\b", ": _Num", params)
            out += ["@overload", line, "@overload", f"def {name}({wide}) -> _Num: ..."]
        else:
            out.append(line)
    if "from array import array" not in out:
        position = next((i for i, line in enumerate(out) if line.startswith("from ")), 0)
        out.insert(position, "from array import array")
    body = "\n".join(out).rstrip("\n") + "\n" + "\n".join(batch_stubs()) + "\n"
    body = re.sub(r"\n{3,}", "\n\n", body)
    if "class _Measured" not in body:
        body = body.replace("\n__version__: str\n", PROTOCOL + "\n__version__: str\n", 1)
    return body.rstrip("\n") + ("\n\n" + marker + forms if marker else "\n")


def main() -> int:
    """Write or check the stub file."""
    current = STUB.read_text()
    wanted = generate(current)
    if "--check" in sys.argv:
        return 0 if wanted == current else 1
    STUB.write_text(wanted)
    return 0


if __name__ == "__main__":
    sys.exit(main())
