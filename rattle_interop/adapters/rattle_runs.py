"""Find consecutive integer groups in input order."""

from __future__ import annotations

import os
import struct
import subprocess
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_RUNS_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_runs_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-runs").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_RUNS_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_SHIFT = 1_000_000_000


def consecutive_groups(samples: list[int] | tuple[int, ...]) -> list[list[int]]:
    """Materialize maximal runs whose adjacent differences are exactly +1.

    Accept a list or tuple of up to one million integers in [-10**9, 10**9].
    The input order is retained, including descending steps and duplicates.
    """
    if not isinstance(samples, (list, tuple)):
        raise TypeError("Expected a list or tuple of integers")
    if len(samples) > 1_000_000:
        raise ValueError("At most 1000000 samples")
    if not samples:
        return []

    # Use a snapshot for the slices, since the caller may own a mutable list.
    values = list(samples)
    words = []
    for value in values:
        if type(value) is not int or not -_SHIFT <= value <= _SHIFT:
            raise ValueError("Expected integers between -1000000000 and 1000000000")
        words.append(value + _SHIFT)
    n = len(values)
    request = bytearray(struct.pack(f"<{n + 3}I", 6, n, 0, *words))
    data = _send(request)
    if len(data) % 4 or len(data) > 4 * n:
        raise RuntimeError("Invalid group result size")
    start = 0
    groups = []
    for end in struct.unpack(f"<{len(data) // 4}I", data):
        if not start < end <= n:
            raise RuntimeError("Invalid group boundary")
        groups.append(values[start:end])
        start = end
    if start != n:
        raise RuntimeError("Missing final group boundary")
    return groups


__all__ = ["consecutive_groups"]
