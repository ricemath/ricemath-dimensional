"""Print the state of the interpreter lock before and after the import of the package.

Run it in a fresh process: `python3 gil_probe.py`, or call `probe` in a spawned process. The output is two words, `before after`, each
`True` or `False`. A Python that has no `sys._is_gil_enabled` always has the lock.
"""

import sys

PACKAGE = "pyrmathdimensional"


def lock_is_on() -> bool:
    """Return True when the interpreter lock is on."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def consistent(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import did not turn the lock on.

    A Python with a lock has it before and after. A free-threaded Python has it in neither.
    """
    return (before, after) == ((False, False) if free_threaded else (True, True))


def probe() -> tuple[bool, bool]:
    """Read the lock, import the package, read the lock again."""
    before = lock_is_on()
    __import__(PACKAGE)
    return before, lock_is_on()


def main() -> None:
    """Print the two values."""
    print(*probe())


if __name__ == "__main__":
    main()
