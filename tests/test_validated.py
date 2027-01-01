import unittest
from unittest.mock import patch
from rattle_interop.validated import fit, _choose


class RouteTests(unittest.TestCase):
    def plan(self, impl, **override):
        options = dict(signature=len, in_domain=lambda x: isinstance(x, str),
                       boundaries=lambda name, fn: True, small={2})
        options.update(override)
        return fit(impl, "ref", {2: (v for v in ["ab", "cd"])}, **options)

    def test_slow_dispatch_is_rejected(self):
        implementations = {"ref": len, "fast": lambda x: len(x)}
        direct = {"ref": [230] * 32, "fast": [80] * 32}
        replay = {"ref": [220] * 32, "__dispatch__": [90] * 28 + [217] * 4}
        with patch("rattle_interop.validated._measure", side_effect=[direct, replay]):
            fn, report = self.plan(implementations)
        self.assertIs(fn, len)
        self.assertEqual(report[2]["proposed"], "fast")
        self.assertEqual(report[2]["chosen"], "ref")

    def test_absent_shape(self):
        def fast(x):
            if x not in ("ab", "cd"):
                raise RuntimeError("unexpected dispatch")
            return len(x)
        with patch("rattle_interop.validated._measure", side_effect=[
            {"ref": [300] * 32, "fast": [100] * 32},
            {"ref": [300] * 32, "__dispatch__": [120] * 32}
        ]):
            fn, report = self.plan({"ref": len, "fast": fast})
        self.assertEqual(report[2]["chosen"], "fast")
        self.assertEqual([fn(v) for v in ["a", "ab", (1, 2), "abc"]], [1, 2, 2, 3])

    def test_thresholds(self):
        ns = {"ref": [60e6] * 16, "host": [18e6] * 16, "worker": [9e6] * 16}
        self.assertEqual(_choose(ns,"ref",["ref","host"],False), "host")
        ns["host"] = [20e6] * 16
        self.assertEqual(_choose(ns,"ref",["ref","host"],False), "worker")
        ns["worker"][-4:] = [15e6] * 4
        self.assertEqual(_choose(ns,"ref",["ref","host"],False), "host")

    def test_contract(self):
        fn, r = self.plan({"ref": len, "bad": lambda x: 1}, boundaries=lambda k, f: k=="ref")
        self.assertIs(fn, len)
        self.assertEqual(r[2]["excluded"], ["bad"])
        self.assertEqual(len(r[2]["ns"]["ref"]), 32)
        with self.assertRaises(ValueError):
            self.plan({"ref": len, "bad": lambda x: 1})
        with self.assertRaises(ValueError):
            self.plan({"ref": len}, boundaries=lambda k, f: False)
        with self.assertRaises(ValueError):
            self.plan({"ref": len}, signature=lambda x: 1)


if __name__ == "__main__":
    unittest.main()
