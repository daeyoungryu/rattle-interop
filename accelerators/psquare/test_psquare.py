"""Run from this directory after building. No external data or packages."""
import math
from pathlib import Path
import random
import struct
import subprocess
import unittest
from psquare_v11 import estimate, estimate_once

ENGINES = ("rust", "rattle", "native")


class Estimates(unittest.TestCase):
    def test_known_results(self):
        fixture = [2,9,3,7,6,7,8,9,11,10,14]
        for engine in ENGINES:
            for xs, p, answer in [
                (fixture,50,7.6875), (fixture,25,6.), ([7,4,9],20,9.),
                ([7,4,9,1],80,9.), ([3,5,2,4,1],50,3.),
                (list(range(1,31)),50,14.651262499216443), ([7.]*10000,95,7.)
            ]:
                self.assertEqual(estimate(xs,p,backend=engine), answer)
            for xs in ([], [1], [2.,4.]):
                self.assertTrue(math.isnan(estimate(xs,50,backend=engine)))

    def test_once(self):
        for engine in ENGINES:
            def call(xs, p=50):
                return estimate_once(xs, p, backend=engine)
            self.assertEqual(call([2,9,3,7,6,7,8,9,11,10,14]), 8.577835648148149)
            self.assertEqual(call(list(range(1,31))), 15.)
            self.assertEqual(call([100,2,3,4,1],10), 3.)
            self.assertTrue(math.isnan(call([])))
            with self.assertRaises(ValueError):
                call([math.inf])
        for args in (["--unknown"], ["--init-once", "--init-once"]):
            for engine in ("rust", "rattle"):
                p = subprocess.run([str(Path(__file__).parent/"build"/engine), *args],
                                   input=struct.pack("<d",50), capture_output=True, timeout=15)
                self.assertEqual((p.returncode, p.stdout), (2,b""))

    def test_parity(self):
        rng = random.Random(231)
        for p in (0, 1, 33.3, 50, 95, 100):
            for values in ([rng.gauss(0.,1.) for _ in range(511)],
                           [float(rng.randrange(4)) for _ in range(211)],
                           [1e100,-1e100,0.] * 100, list(range(512,0,-1))):
                a, b, c = [estimate(values,p,backend=e) for e in ENGINES]
                self.assertEqual(a,b)
                self.assertEqual(b,c)
                self.assertTrue(min(values) <= a <= max(values))

    def test_limits(self):
        for engine in ENGINES:
            self.assertEqual(estimate([0.]*1000000, backend=engine),0.)
            for xs,p in (([0.]*1000001,50),([math.nan],90),([math.inf],50),
                         ([1e101],100),([],101),([],math.nan),([],-0.5)):
                with self.assertRaises(ValueError):
                    estimate(xs,p,backend=engine)
            for xs in ([True], ["4"], None):
                with self.assertRaises(TypeError):
                    estimate(xs,50,backend=engine)

    def test_framing(self):
        for engine in ("rust","rattle"):
            for buf in (b"", b"x", bytes(9), struct.pack("<dd",50,math.nan), bytes(8000009)):
                r = subprocess.run([str(Path(__file__).parent/"build"/engine)],
                                   input=buf, timeout=15, capture_output=True)
                self.assertEqual((r.returncode,r.stdout),(2,b""))


if __name__ == "__main__":
    unittest.main()
