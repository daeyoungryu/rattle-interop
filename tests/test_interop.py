import io
import json
import unittest

import rattle_interop as ri
from rattle_interop.__main__ import serve
from rattle_interop.builder import CATALOG, EXAMPLES, verify_source


class CatalogTests(unittest.TestCase):
    def test_methods(self):
        self.assertEqual(len(ri.packages()), 37)
        examples = [(r["request"]["package"], r["request"]["method"]) for r in EXAMPLES]
        self.assertCountEqual(
            examples, [(k, m) for k, v in CATALOG.items() for m in v["methods"]]
        )
        for name in ri.packages():
            verify_source(name)

    def test_rejected(self):
        for req in [
            [],
            {},
            {"package": "edit", "args": [], "backend": "rust"},
            {"package": "edit", "method": "_engine", "args": []},
            {"package": "../dtw", "args": []},
        ]:
            with self.assertRaises(ValueError):
                ri.invoke(req)

    def test_recovery(self):
        stream = io.BytesIO(b'\xff\n{}\n{"package":"luhn","args":[NaN]}\n')
        output = io.StringIO()
        serve(stream, output, "rust")
        rows = [json.loads(l) for l in output.getvalue().splitlines()]
        self.assertEqual([r["ok"] for r in rows], [False] * 3)


if __name__ == "__main__":
    unittest.main()
