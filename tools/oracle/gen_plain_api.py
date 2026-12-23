"""Generate plain-call compatibility data and the uncertainty scope page.

Run: cargo test --offline --locked -j 2 --test plain_api_unchanged \
    dump_plain_snapshot -- --nocapture | python3 -I tools/oracle/gen_plain_api.py
The Rust command prints actual calls and source declarations; it never writes data.
This is a compatibility snapshot, not an independent numerical oracle.
"""

import re
import runpy
import sys
from collections import Counter
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]


def scalar_details(key: str) -> tuple[str, str, str]:
    """Read validation and product factors directly from a scalar implementation."""
    module, name = key.split("::")
    source = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
    declaration = re.search(rf"^pub fn {name}<", source, re.MULTILINE)
    if declaration is None:
        msg = f"Missing scalar declaration: {key}"
        raise ValueError(msg)
    body = source[declaration.start():].split("\n}", 1)[0]
    rules = re.findall(r'check\("(\w+)", \w+, Rule::(\w+)\)', body)
    labels = {"Positive": "> 0", "NonNegative": ">= 0", "Finite": "any sign"}
    limits = "; ".join(f"{n} {labels[r]}" for n, r in rules)
    if name == "eckert":
        limits += "; dt != 0"
    match = re.search(r"(sqrt_ratio|ratio)\(&\[([^]]*)\], &\[([^]]*)\]\)", body)
    if match is None:
        msg = f"Unrecognized scalar method: {key}"
        raise ValueError(msg)
    method, num, den = match.groups()
    powers = Counter(num.replace(",", " ").split())
    powers.subtract(den.replace(",", " ").split())
    root = 2 if method == "sqrt_ratio" else 1
    formula = f"({num.replace(', ', ' * ')}) / ({den.replace(', ', ' * ')})"
    if root == 2:
        formula = f"sqrt({formula})"
    seams = [zero_seam(n, powers[n], root, r) for n, r in rules
             if r != "Positive" and not (name == "eckert" and n == "dt")]
    if name == "eckert":
        seams.append("dt=0: excluded pole; limits -inf/+inf, slopes -inf/-inf; "
                     "jump (no finite step)")
    return limits, formula, "; ".join(seams) or "none in the valid domain"


def zero_seam(name: str, power: int, root: int, rule: str) -> str:
    """Compute the zero limits with other arguments one, using 50-digit arithmetic."""
    exponent = mp.mpf(power) / root
    step = mp.power(mp.mpf(0), exponent)
    slope = exponent * mp.power(mp.mpf(0), exponent - 1) if exponent >= 1 else mp.inf
    if exponent < 1:
        right = "+inf"
        classification = "corner (vertical tangent; linear propagation fails)"
    else:
        # Differentiate the defining power at a representable interior point.
        derivative = mp.diff(lambda x: x ** exponent, mp.mpf(1))
        assert derivative == exponent
        right = mp.nstr(slope, 8)
        classification = ("smooth zero crossing; no formula seam" if rule == "Finite"
                          else "domain boundary; no formula seam")
    left = right if rule == "Finite" else "outside domain"
    return (f"{name}=0: step {mp.nstr(step, 8)}, slopes {left}/{right}; "
            f"{classification}")


def scope_page(rows: list[str]) -> str:
    """Make one explicit scope decision per source declaration."""
    shared = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    lines = [
        "# Uncertainty scope", "", str(shared["LANGUAGES"]), "",
        "Real scalar inputs can carry uncertainty in a future API. Plain calls keep their",
        "current signatures and results. This table covers the public Rust API; root",
        "re-exports refer to the same function. C scalar twins follow the Rust decisions.", "",
        "## Reading the limits and seams", "",
        "Every scalar input must be finite. The limits below apply to both f64 and f32.",
        "A finite output is required; overflow returns NoValue. Underflow and rounding",
        "are shared floating-point limits, rather than changes of physical regime.",
        "There are no table rows, clamps, empirical regimes or piecewise correlations.",
        "The scaled method changes its binary representation at powers of two and at",
        "odd exponents before a square root; its real value and derivatives agree on",
        "both sides. For every such representation seam the ideal step is 0 and",
        "each partial slope is p*y/x (p is the net factor power, halved for sqrt).",
        "These representation seams meet the corner threshold and have smooth slopes.", "",
        "Zero seams below use all other inputs equal to 1 in coherent test units.",
        "Slopes are left/right derivatives with respect to the named input. An invalid",
        "side has no API value or slope; it is never silently extended. Positive-only",
        "boundaries at zero are excluded, with no valid two-sided comparison.",
        "For a typical expected output std_dev of 0.01 in these normalized test cases,",
        "the corner/jump threshold is 0.0001 (1 percent). A zero step meets the corner",
        "threshold; equal finite slopes further identify a smooth seam. A vertical",
        "tangent needs special treatment even though the value is continuous.",
        "The excluded Eckert pole has no finite step and cannot be propagated across.",
        "No universal caller std_dev is assumed outside these illustrative test cases.", "",
        "## Public function decisions", "",
        ("| Function | Decision | Input limits | Defining product | "
         "Seams: step, slopes and result |"),
        "|---|---|---|---|---|",
    ]
    for row in rows:
        key, signature = row.split("\t", 1)
        if not key.startswith("rust "):
            continue
        key = key.removeprefix("rust ")
        if "<T: Float>" in signature and "[" not in signature:
            limits, formula, seams = scalar_details(key)
            lines.append(f"| `{key}` | in scope | {limits} | `{formula}` | {seams} |")
        else:
            reason = "exact or integer operation"
            if key.startswith("float::"):
                reason = "float implementation helper"
            elif "[" in signature:
                reason = "takes or returns arrays/slices"
            elif key.startswith("notation::"):
                reason = "text helper"
            elif key.startswith("uncertain::"):
                reason = "optional uncertainty value helper"
            elif key.startswith("catalog::"):
                reason = "catalog lookup helper"
            lines.append(f"| `{key}` | out: {reason} | — | — | — |")
    lines += ["", "## Shared function descriptions", ""]
    canonical = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    sections = shared["sections"](canonical)
    _, required = shared["public_names"]()
    for name in sorted(required):
        description = shared["words"](sections[name][0])
        lines += [f"### {name}", "", f"**In plain words:** {description}", ""]
    lines += [
        "", "No batch, SIMD or callback functions are currently public. Array-based",
        "pi_value and prototype_value remain excluded despite their scalar results.", "",
        "## Release notes", "",
        "This inventory records the plain API before uncertainty support.", "",
        "## Technical notes", "",
        f"Generated with mpmath {mp.__version__}, mp.dps=50, from src/ validation and factors.",
        "Regenerate with the command in tests/plain_api_unchanged.rs. The scope coverage",
        "test reads the source declarations independently and rejects a missing decision.",
        "Product and square-root formulas were read directly from src/flow.rs, forces.rs,",
        "heat.rs, mass.rs, convection.rs and scaled.rs; no external formula source was read.", "",
        str(shared["FOOTER"]), "",
    ]
    return "\n".join(lines)


def main() -> None:
    """Write generated files only after complete, successful snapshot output."""
    text = sys.stdin.read()
    rows = text.split("BEGIN PLAIN SNAPSHOT\n", 1)[1].split("END PLAIN SNAPSHOT", 1)[0]
    if "test result: ok." not in text:
        msg = "snapshot test did not succeed"
        raise ValueError(msg)
    with mp.workdps(50):
        page = scope_page(rows.strip().splitlines())
    (ROOT / "tests/data/plain_api.txt").write_text(
        "# Generated by tools/oracle/gen_plain_api.py; do not edit.\n"
        "# Compatibility baseline only: actual Rust result bits, not oracle values.\n"
        "# Points: base=1.125,2.75,7.375; argument i (one-based)=base+i*0.125.\n"
        + rows, encoding="utf-8",
    )
    (ROOT / "docs/uncertainty-scope.md").write_text(page, encoding="utf-8")


if __name__ == "__main__":
    main()
