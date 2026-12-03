"""Print the same lines as capi/examples/example.c through the Python package."""

import sys

import ricemath_dimensional as dim


def line(text: str) -> None:
    """Write one output line."""
    sys.stdout.write(text + "\n")


def main() -> None:
    """Run the calls of the C example and print each result in its format."""
    # Test numbers in coherent units, not material property data.
    variables = [(0, 2, 0, 0, 0, 0, 0), (0, 1, 0, 0, 0, 0, 0), (0, 0, 1, 0, 0, 0, 0)]
    nullspace = [(0, 0, 1, 0, 0, 0, 0), (0, 1, 0, 0, 0, 0, 0)]
    nullspace += [(1, 0, 0, 0, 0, 0, 0), (0, 1, -2, 0, 0, 0, 0)]
    pressure = (1, -1, -2, 0, 0, 0, 0)
    repeating = dim.default_repeating(variables, 2)
    group = dim.pi_groups(variables, repeating, 1)[0]
    basis = dim.nullspace_basis(nullspace, 1)[0]
    number = dim.find("Re")
    line(f"Re: {dim.reynolds(998.2, 1.5, 0.05, 0.001002):.15g}")
    line(f"Re f32: {dim.reynolds_f32(998.2, 1.5, 0.05, 0.001002):.6g}")
    line(f"rank: {dim.rank(variables)}")
    line("repeating: " + " ".join(str(i) for i in repeating))
    line("pi: " + " ".join(f"{q.numerator}/{q.denominator}" for q in group[:3]))
    line("nullspace: " + " ".join(str(x) for x in basis[:4]))
    line(f"pressure: {dim.format_dimension(pressure, 64)}")
    line(f"catalog: {number.name}; {number.function}; {number.definition}")
    try:
        dim.reynolds(998.2, 1.5, 0.05, 0)
    except dim.DimensionalError as error:
        line(
            f"error: {error.status}; kind {int(error.kind)}; {error.kind_name}; "
            f"position {error.position}; field {error.name}"
        )


main()
