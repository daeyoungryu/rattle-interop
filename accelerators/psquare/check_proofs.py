"""Confirm all eleven local postconditions reject a contradictory replacement."""
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "tools"))
import check_contracts as checks


def verify():
    text = (here / "main.rt").read_text(encoding="utf-8")
    runner = checks.check_rattle()
    checks.compile_case(runner, "psquare", text)
    clauses = list(checks.CLAUSE.finditer(text))
    if len(clauses) != 11:
        raise RuntimeError("unexpected number of clauses")
    for clause in clauses:
        fn = re.findall(r"\bfn (\w+)\(", text[:clause.start()])[-1]
        bad = (text[:clause.start()] + "        ensures { ¬ (result ≡ result) }"
               + text[clause.end():])
        checks.compile_case(runner, "psquare", bad, fn)
    print(len(clauses), "rejections confirmed")


if __name__ == "__main__":
    verify()
