import unittest
from rattle_interop.calibration import rank, compare, Router, calibrate


class Tests(unittest.TestCase):
    def test_ranking(self):
        t = {"base": [220] * 32, "fast": [100] * 32, "noisy": [30] * 28 + [210] * 4}
        r = rank(t, "base")
        self.assertEqual((r["chosen"], r["fastest"]), ("fast", "noisy"))
        self.assertEqual(rank(t, "base", eligible=["base", "noisy"])["chosen"], "base")
        self.assertFalse(compare(t, "fast", ["base"])["release_speed_gate"])

    def test_best_control_must_also_lose(self):
        t = {"orig": [250] * 32, "host": [110] * 32, "ffi": [60] * 28 + [105] * 4}
        r = rank(t, "orig", controls=["host"])
        self.assertEqual((r["chosen"], r["fastest"]), ("host", "ffi"))

    def test_gate(self):
        t = {"a": [45e6] * 16, "b": [20e6] * 16, "c": [10e6] * 16}
        self.assertTrue(compare(t, "c", ["a", "b"])["release_speed_gate"])
        t["b"][-4:] = [19e6] * 4
        self.assertFalse(compare(t, "c", ["a", "b"])["release_speed_gate"])

    def test_reject(self):
        for row in [[1] * 15, [1] * 17, [1] * 31, [float("nan")] * 16, [0] * 16]:
            with self.assertRaises(ValueError):
                rank({"a": row}, "a")
        with self.assertRaises(ValueError):
            calibrate({"a": abs, "b": lambda x: x}, "a", {1: [-3]})

    def test_route(self):
        p = {1: rank({"a": [300] * 32, "b": [100] * 32}, "a")}
        router = Router(
            {"a": lambda x: "base", "b": lambda x: "fast"},
            "a",
            p,
            len,
            lambda x: type(x) is str,
        )
        self.assertEqual(
            [router(x) for x in ["a", "ab", None]], ["fast", "base", "base"]
        )
        self.assertEqual(Router({"a": abs}, "a", p, lambda v: 1, lambda v: True)(-2), 2)

    def test_real_calibration(self):
        f = {"ref": lambda s: sum(int(x) for x in s), "sum": sum}
        r = calibrate(f, "ref", {8: [list(range(8)), [1] * 8], 100: [list(range(100))]})
        self.assertEqual(len(r[8]["ns"]["sum"]), 32)
        instance = Router(
            f,
            "ref",
            r,
            len,
            lambda seq: type(seq) is list and all(type(x) is int for x in seq),
        )
        for n in [0, 1, 8, 20, 100, 101]:
            self.assertEqual(instance(list(range(n))), n * (n - 1) // 2)
        self.assertEqual(instance(["3", "5"]), 8)


if __name__ == "__main__":
    unittest.main()
