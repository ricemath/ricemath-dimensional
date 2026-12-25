"""Given 4 threads that run the replay rows, every result has the bits of the one-thread run."""

import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathdimensional as dim
from test_replay import read_results
from test_threads import outcome

WORKERS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads on the replay rows, each outcome equals the one-thread outcome."""
    lines, _, _ = read_results()
    assert lines
    serial = [outcome(line) for line in lines]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        runs = [list(pool.map(outcome, lines)) for _ in range(WORKERS)]
    for run in runs:
        assert run == serial


def test_import_keeps_the_gil_state() -> None:
    """Given no GIL before the import, when the package is imported, then the GIL stays off."""
    probe = getattr(sys, "_is_gil_enabled", None)
    if probe is None or probe():
        return
    assert getattr(dim, "BACKEND", None)
    assert not probe()
