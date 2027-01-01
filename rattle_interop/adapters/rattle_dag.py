"""Group integer jobs into parallel dependency layers."""

from __future__ import annotations

import os
import struct
import subprocess
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_DAG_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_dag_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-dag").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_DAG_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


def dependency_layers(dependencies: dict[int, set[int]]) -> list[set[int]]:
    """Group jobs by earliest runnable step, following toposort's self-edge rule.

    Supply every node as a key, including roots. IDs must be 0 through N-1.
    The limits are 100,000 jobs and 1,000,000 edges. Cycles raise ValueError.
    """
    if not isinstance(dependencies, dict):
        raise TypeError("Expected a dictionary of prerequisite sets")
    n = len(dependencies)
    if n > 100_000 or any(type(k) is not int or not 0 <= k < n for k in dependencies):
        raise ValueError("Expected dense integer IDs for at most 100000 jobs")
    if not n:
        return []
    words = []
    for job in range(n):
        parents = dependencies[job]
        if not isinstance(parents, (set, frozenset)):
            raise TypeError("Each job needs a set of prerequisites")
        if len(words) - job + len(parents) > 1_000_000:
            raise ValueError("At most 1000000 dependencies")
        if any(type(k) is not int or not 0 <= k < n for k in parents):
            raise ValueError("Prerequisite outside the graph")
        words.append(len(parents))
        words.extend(parents)
    data = bytearray(struct.pack("<IIII", 13, 1, len(words), n))
    data.extend(struct.pack(f"<{len(words)}I", *words))
    try:
        raw = _send(data)
    except InvalidInput as exc:
        raise ValueError("Circular dependency") from exc
    if len(raw) != 4 * n:
        raise RuntimeError("Unexpected dependency count")
    depths = struct.unpack(f"<{n}I", raw)
    if max(depths) >= n:
        raise RuntimeError("Invalid dependency depth")
    levels = [set() for _ in range(max(depths) + 1)]
    for job, depth in enumerate(depths):
        levels[depth].add(job)
    return levels


__all__ = ["dependency_layers"]
