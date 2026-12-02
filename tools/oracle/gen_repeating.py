"""Generate exact repeating-set data using independent Fraction and numpy ranks."""

from __future__ import annotations

import argparse
import pathlib
import sys

import fluids
import mpmath
import numpy as np
import scipy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo

ROOT = pathlib.Path(__file__).resolve().parents[2]


def rank_x(variables: list[list[int]]) -> int:
    """Route X, including the empty matrix convention."""
    return int(np.linalg.matrix_rank(np.array(variables).T)) if variables else 0


def evaluate(variables: list[list[int]], indices: list[int], size: int | None, rank: object) -> str:
    """Evaluate either function by a greedy rank walk, independently of Rust."""
    fo.check_variables(variables)
    name = "repeating" if size is None else "order"
    if (size is not None and len(indices) != len(variables)) or any(
        i < 0 or i >= len(variables) for i in indices
    ) or len(set(indices)) != len(indices):
        raise fo.InputError(name)
    if size is None:
        return str(int(len(indices) == rank(variables) == rank([variables[i] for i in indices])))
    chosen = []
    for i in indices:
        if rank([variables[j] for j in [*chosen, i]]) > len(chosen):
            chosen.append(i)
    if size < len(chosen):
        raise fo.InputError("out")
    return ",".join(map(str, [len(chosen), *chosen]))


def main() -> None:
    """Read existing variable sets and write only tests/data/repeating.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    sets = []
    for line in (ROOT / "tests/fixtures/exact.tsv").read_text().splitlines():
        if not line.startswith("pi_groups\t"):
            continue
        args = list(map(int, line.split("\t")[1].split(",")))
        n = args[0]
        variables = [args[1 + 7 * i : 8 + 7 * i] for i in range(n)]
        try:
            fo.check_variables(variables)
        except fo.InputError:
            continue
        if variables not in sets and (len(sets) < 3 or n == 16 or fo.rank_o(variables) == 0):
            sets.append(variables)
    rows = []

    def emit(variables: list[list[int]], indices: list[int], size: int | None) -> None:
        function = "is_repeating_set" if size is None else "repeating_by_preference"
        tail = [len(indices), *indices] if size is None else [*indices, size]
        args = [len(variables), *(e for v in variables for e in v), *tail]
        try:
            value = evaluate(variables, indices, size, fo.rank_o)
            x = evaluate(variables, indices, size, rank_x)
            assert value == x
            error = "-"
        except fo.InputError as exc:
            error, value, x = f"InvalidInput:{exc}", "-", "-"
        rows.append("\t".join([function, ",".join(map(str, args)), error, value, x]))

    rng = np.random.default_rng(20261201)
    for variables in sets:
        n = len(variables)
        for order in [list(range(n)), list(reversed(range(n))), rng.permutation(n).tolist()]:
            emit(variables, order, n)
            chosen = []
            for i in order:
                if fo.rank_o([variables[j] for j in [*chosen, i]]) > len(chosen):
                    chosen.append(i)
            emit(variables, chosen, None)
    variables = sets[0]
    n = len(variables)
    for order, size in [(list(range(n)), 0), ([], 0), ([0] * n, 0), ([*range(1, n), n], n)]:
        emit(variables, order, size)
    for indices in [[], [0, 0], [n], list(range(n))]:
        emit(variables, indices, None)
    for bad in [[], [[0] * 7] * 17, [[17] + [0] * 6], [[-17] + [0] * 6]]:
        emit(bad, [], 0)
        emit(bad, [99, 99], None)
    emit([[0, 1, 0, 0, 0, 0, 0], [0, 2, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0]], [0, 1], None)
    header = (
        f"# generator: tools/oracle/gen_repeating.py 1.0; date {date}; python {sys.version.split()[0]}; "
        f"mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
        f"fluids {fluids.__version__}\n"
        "# exact; O: greedy Fraction rank; X: greedy numpy.linalg.matrix_rank; errors: InvalidInput:name\n"
        "# args: n, 7 exponents per variable, order then out.len; or count then repeating indices\n"
        "function\targs\terror\tvalue\tx\n"
    )
    path = ROOT / "tests/data/repeating.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
