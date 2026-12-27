"""Negative controls. These tests need neither a GPU nor a display."""
import unittest
from budgets import Sample, budget


class BudgetTests(unittest.TestCase):
    idle = Sample(3_000_000_000, 200_000, 0, 0, 2, 2, 0, 0, 0)
    active = Sample(200_000_000, 20_000_000, 2, 0, 2, 0, 120, 6_000, 10_000_000)

    def test_boundaries(self):
        budget(self.idle, self.active, 2)
        budget(self.idle._replace(wakes=3), self.active._replace(presents=4), 2)
        budget(self.idle, self.active._replace(allocs=0, alloc_bytes=0), 2)

    def test_idle_regressions(self):
        for bad in (dict(elapsed_ns=1), dict(wakes=0), dict(wakes=4), dict(presents=1),
                    dict(failures=1), dict(allocs=1), dict(alloc_bytes=1), dict(present_ns=1),
                    dict(process_ns=30_000_000)):
            with self.subTest(**bad), self.assertRaises(AssertionError):
                budget(self.idle._replace(**bad), self.active, 2)

    def test_active_regressions(self):
        for bad in (dict(failures=1), dict(presents=1), dict(presents=5), dict(allocs=1025),
                    dict(alloc_bytes=131073), dict(present_ns=0), dict(present_ns=20_000_001)):
            with self.subTest(**bad), self.assertRaises(AssertionError):
                budget(self.idle, self.active._replace(**bad), 2)


if __name__ == "__main__":
    unittest.main()
