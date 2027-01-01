"""Build only catalogued, hash-pinned sources. No downloads or import-time builds."""

from __future__ import annotations

import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CATALOG = json.loads((ROOT / "catalog.json").read_text(encoding="utf-8"))
EXAMPLES = json.loads((ROOT / "examples.json").read_text(encoding="utf-8"))
REVISION = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
ENGINES = ("rattle", "rust")
# All included kernels use a Rust body with a small set of local annotations.
# The standard Rust comparison build has no formal verification.
_ANNOTATIONS = re.compile(
    r"^[ \t]*(?:#!\[dialect\((?:Rust|Rattle)\)\]|#\[total\]|ensures \{.*\})[ \t]*$",
    re.MULTILINE,
)


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def paths(name: str):
    if name not in CATALOG:
        raise ValueError(f"Unknown package {name!r}. Run rattle-interop list.")
    module = "rattle_" + name.replace("-", "_")
    return ROOT / "kernels" / (name + ".rt"), ROOT / "adapters" / (module + ".py")


def verify_source(name: str):
    src, adapter = paths(name)
    item = CATALOG[name]
    if (
        digest(src) != item["source_sha256"]
        or digest(adapter) != item["adapter_sha256"]
    ):
        raise RuntimeError(f"{name} source differs from catalog.json")
    return src, adapter


def backend(value=None) -> str:
    value = (
        value
        if value is not None
        else os.environ.get("RATTLE_INTEROP_BACKEND", "rattle")
    )
    if value not in ENGINES:
        raise ValueError("Choose rattle or rust")
    return value


def bin_dir(engine: str) -> Path:
    engine = backend(engine)
    folder = os.environ.get("RATTLE_INTEROP_HOME")
    if folder:
        base = Path(folder).expanduser()
        if not base.is_absolute():
            raise ValueError("RATTLE_INTEROP_HOME must be absolute")
    else:
        base = Path.home() / ".cache" / "rattle-interop"
    rev = digest(ROOT / "catalog.json")[:16]
    return base / rev / (platform.system() + "-" + platform.machine()) / engine


def worker(name: str, engine=None) -> Path:
    engine = backend(engine)
    verify_source(name)
    file = bin_dir(engine) / name
    receipt = file.with_suffix(".sha256")
    if not file.is_file() or not receipt.is_file():
        raise FileNotFoundError(f"Run rattle-interop build {name} --backend {engine}")
    if not os.access(file, os.X_OK) or digest(file) != receipt.read_text().strip():
        raise RuntimeError(f"Invalid worker. Rebuild {name} with --force.")
    return file


def check_rattle():
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise RuntimeError(
            "The pinned Rattle toolchain requires Linux x86-64 with AVX2"
        )
    info = Path("/proc/cpuinfo")
    if info.exists() and "avx2" not in info.read_text().lower().split():
        raise RuntimeError("AVX2 is required for the pinned toolchain")
    runner = shutil.which("rattle-run")
    if runner is None:
        raise RuntimeError("Install the pinned rattle-run or choose --backend rust")
    home = Path(os.environ.get("RATTLE_HOME", Path(runner).resolve().parents[1]))
    if (home / "UPSTREAM_COMMIT").read_text().strip() != REVISION:
        raise RuntimeError(f"Expected Rattle revision {REVISION}")
    return runner


def build(name: str, engine=None, *, force=False) -> Path:
    """Compile one local, trusted source and atomically install its executable."""
    engine = backend(engine)
    src, _ = verify_source(name)
    dest = bin_dir(engine)
    dest.mkdir(mode=0o700, parents=True, exist_ok=True)
    target = dest / name
    if not force and target.exists():
        return worker(name, engine)
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        tmp = Path(tmp)
        binary = tmp / "worker"
        env = os.environ.copy()
        if engine == "rust":
            compiler = shutil.which("rustc")
            if not compiler:
                raise RuntimeError("rustc is required for --backend rust")
            rust = tmp / "main.rs"
            rust.write_text(
                _ANNOTATIONS.sub("", src.read_text(encoding="utf-8")), encoding="utf-8"
            )
            cmd = [
                compiler,
                "--edition=2021",
                "-O",
                "-C",
                "overflow-checks=yes",
                "-C",
                "strip=symbols",
                str(rust),
                "-o",
                str(binary),
            ]
        else:
            runner = check_rattle()
            crate = tmp / "project"
            (crate / "src").mkdir(parents=True)
            (crate / "proofs").mkdir()
            shutil.copyfile(src, crate / "src/main.rt")
            (crate / "proofs/Lib.antt").write_text(
                "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n",
                encoding="utf-8",
            )
            env["XDG_CACHE_HOME"] = str(tmp / "cache")
            cmd = [
                runner,
                "--name",
                "rattle_" + name.replace("-", "_"),
                "--proved",
                "--release",
                "--threads",
                "4",
                "--build-only",
                "-o",
                str(binary),
                str(crate),
            ]
        subprocess.run(cmd, env=env, check=True, timeout=600, stdout=subprocess.DEVNULL)
        binary.chmod(0o700)
        stamp = tmp / "digest"
        stamp.write_text(digest(binary) + "\n")
        os.replace(binary, target)
        os.replace(stamp, target.with_suffix(".sha256"))
    return worker(name, engine)
