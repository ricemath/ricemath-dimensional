"""The compiled module declares `gil_used = false`: the import must not turn the lock on."""

import sysconfig
from concurrent.futures import ProcessPoolExecutor
from multiprocessing import get_context

from gil_probe import consistent, probe

FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state does not change."""
    with ProcessPoolExecutor(max_workers=1, mp_context=get_context("spawn")) as pool:
        before, after = pool.submit(probe).result()
    assert consistent(before=before, after=after, free_threaded=FREE_THREADED)
    if FREE_THREADED:
        assert not before
        assert not after
    else:
        assert before == after


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a pair that changes, when it is compared, then it is not consistent."""
    assert not consistent(before=False, after=True, free_threaded=True)
    assert not consistent(before=True, after=False, free_threaded=False)
    assert not consistent(before=True, after=True, free_threaded=True)
    assert consistent(before=True, after=True, free_threaded=False)
    assert consistent(before=False, after=False, free_threaded=True)
