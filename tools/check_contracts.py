"""Independently check that falsifying each local postcondition blocks a build.

Run from a checkout with the pinned Rattle toolchain. Never edit a snapshot.
This test does not evaluate completeness of any specification.
"""

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from rattle_interop.builder import CATALOG, check_rattle, verify_source  # noqa: E402

CLAUSE = re.compile(r"(?m)^[ \t]*ensures \{[^\n]+\}")
TACTIC = "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n"


def compile_case(runner, name, source, function=None):
    with tempfile.TemporaryDirectory() as td:
        base = Path(td).resolve()
        crate = base / "project"
        (crate / "src").mkdir(parents=True)
        (crate / "proofs").mkdir()
        (crate / "src/main.rt").write_text(source, encoding="utf-8")
        (crate / "proofs/Lib.antt").write_text(TACTIC, encoding="utf-8")
        out = base / "worker"
        result = subprocess.run(
            [
                runner,
                "--name",
                "rattle_" + name.replace("-", "_"),
                "--proved",
                "--release",
                "--threads",
                "2",
                "--build-only",
                "-o",
                str(out),
                str(crate),
            ],
            capture_output=True,
            timeout=600,
            env=dict(os.environ, XDG_CACHE_HOME=str(base / "cache")),
        )
        log = (result.stdout + result.stderr).decode("utf-8", errors="replace")
        if function is None:
            if result.returncode or not out.is_file():
                raise RuntimeError(f"{name} failed the unchanged build\n{log}")
        else:
            rejected = any(
                function in l and "has goals that its tactic doesn't prove" in l
                for l in log.splitlines()
            )
            if result.returncode == 0 or out.exists() or not rejected:
                raise RuntimeError(f"Unexpected response for {name}.{function}\n{log}")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("packages", nargs="+", help="Package names or all")
    ap.add_argument(
        "--list", action="store_true", help="Inspect only, without compiling"
    )
    args = ap.parse_args()
    names = sorted(CATALOG) if args.packages == ["all"] else sorted(set(args.packages))
    if not set(names) <= CATALOG.keys():
        ap.error("Unknown package")
    runner = None if args.list else check_rattle()
    total = 0
    for name in names:
        src = verify_source(name)[0].read_text(encoding="utf-8")
        found = list(CLAUSE.finditer(src))
        if len(found) != CATALOG[name]["local_ensures"]:
            raise RuntimeError(f"Catalog count differs for {name}")
        if runner:
            compile_case(runner, name, src)
        for m in found:
            function = re.findall(r"\bfn (\w+)\(", src[: m.start()])[-1]
            if runner:
                bad = (
                    src[: m.start()]
                    + "        ensures { ¬ (result ≡ result) }"
                    + src[m.end() :]
                )
                compile_case(runner, name, bad, function)
            total += 1
        print(f"{name} {len(found)}", flush=True)
    print(total, "rejections confirmed" if runner else "local postconditions listed")


if __name__ == "__main__":
    main()
