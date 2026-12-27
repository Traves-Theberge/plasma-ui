"""Budgets for an idle window and discrete, nonanimated native actions."""
from typing import NamedTuple


class Sample(NamedTuple):
    elapsed_ns: int
    process_ns: int
    presents: int
    failures: int
    wakes: int
    timeouts: int
    allocs: int
    alloc_bytes: int
    present_ns: int


def budget(idle: Sample, active: Sample, changes: int):
    """Check a three-second idle interval followed by discrete edits."""
    if idle.elapsed_ns < 3_000_000_000 or not 0 < idle.wakes <= 3:
        raise AssertionError(("idle poll returns", idle))
    if idle.presents or idle.failures or idle.present_ns or idle.allocs or idle.alloc_bytes:
        raise AssertionError(("unexpected idle work", idle))
    if idle.process_ns * 100 >= idle.elapsed_ns:
        raise AssertionError(("idle CPU", idle))
    if changes < 1 or not changes <= active.presents <= 2 * changes or active.failures:
        raise AssertionError(("active frames", active))
    if not 0 < active.present_ns <= active.process_ns:
        raise AssertionError(("presentation clock", active))
    if active.allocs > changes * 512 or active.alloc_bytes > changes * 65536:
        raise AssertionError(("active allocation requests", active))
