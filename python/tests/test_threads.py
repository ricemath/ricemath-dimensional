"""Given 8 threads that run every function 4 times, every result equals the serial run."""

from concurrent.futures import ThreadPoolExecutor

import ricemath_dimensional as dim
from test_replay import TABLE, Line, bits_text, read_results

WORKERS = 8
REPEATS = 4
Outcome = tuple[str, str, int, str]


def outcome(line: Line) -> Outcome:
    """Run one line: the result bits, or the error class, status and name."""
    function = getattr(dim, line.function)
    if line.precision == "f32":
        function = getattr(dim, line.function + "_f32", function)
    try:
        values = TABLE[line.function](function, line.args)
    except dim.DimensionalError as error:
        return "", type(error).__name__, error.status, error.name
    return bits_text(values), "", 0, ""


def test_threads_equal_serial() -> None:
    """Given 8 threads and 4 runs of each line, every outcome equals the serial outcome."""
    # The C library has no state, each call makes its own detail struct and ctypes
    # releases the interpreter lock during the native call, so the threads really overlap.
    lines, _, _ = read_results()
    assert lines
    serial = [outcome(line) for line in lines]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        runs = [pool.map(outcome, lines) for _ in range(REPEATS)]
        results = [list(run) for run in runs]
    for result in results:
        assert result == serial
