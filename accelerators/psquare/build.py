"""Build in this directory with the pinned toolchain of rattle-interop."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BASE = Path(__file__).resolve().parent
sys.path.insert(0, str(BASE.parents[1]))
from rattle_interop.builder import _ANNOTATIONS, check_rattle


def run(engine):
    out = BASE / "build"
    out.mkdir(exist_ok=True)
    source = (BASE / "main.rt").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory(dir=out) as t:
        tmp = Path(t)
        if engine == "rattle":
            p = tmp / "project"
            (p / "src").mkdir(parents=True)
            (p / "proofs").mkdir()
            (p / "src/main.rt").write_text(source, encoding="utf-8")
            (p / "proofs/Lib.antt").write_text(
                "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n"
            )
            subprocess.run(
                [check_rattle(), "--name", "psquare11", "--proved", "--release",
                 "--threads", "2", "--build-only", "-o", str(tmp / engine), str(p)],
                env=dict(os.environ, XDG_CACHE_HOME=str(tmp / "cache")), check=True,
            )
        else:
            rust = tmp / "core.rs"
            rust.write_text(_ANNOTATIONS.sub("", source), encoding="utf-8")
            flags = ["rustc", "--edition=2021", "-O", "-C", "overflow-checks=yes"]
            subprocess.run(flags + [str(rust), "-o", str(tmp / engine)], check=True)
            library = tmp / "lib.rs"
            library.write_bytes((BASE / "lib.rs").read_bytes())
            subprocess.run(flags + ["--crate-name=psquare11", "--crate-type=cdylib,rlib",
                                    "--out-dir", str(tmp), str(library)], check=True)
            for name in ("libpsquare11.so", "libpsquare11.rlib"):
                os.replace(tmp / name, out / name)
        os.replace(tmp / engine, out / engine)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("backend", choices=("rust", "rattle"))
    run(parser.parse_args().backend)
