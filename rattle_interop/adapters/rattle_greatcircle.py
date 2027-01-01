"""Batch spherical distance in kilometres for latitude and longitude pairs."""

from __future__ import annotations

import os
import struct
import subprocess
from itertools import chain
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_GREATCIRCLE_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_greatcircle_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-greatcircle").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_GREATCIRCLE_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


def _call(op, count, data):
    if count > 500_000 or len(data) + 16 > _MAX_BYTES:
        raise ValueError("At most 500000 items, 16 MiB including framing")
    raw = bytearray(struct.pack("<4I", op, 1, (len(data) + 3) // 4, count))
    raw.extend(data)
    raw.extend(bytes(-len(data) % 4))
    try:
        return _send(raw)
    except InvalidInput as exc:
        raise ValueError("Value outside the supported format or range") from exc


def great_circle_km(pairs) -> list[float]:
    """Spherical km between (lat, lon) pairs in degrees. Radius 6371.009 km."""
    n = len(pairs)
    if not n:
        return []
    if n > 500_000 or any(
        len(pair) != 2 or any(len(p) != 2 for p in pair) for pair in pairs
    ):
        raise ValueError("Expected at most 500000 pairs of 2D locations")
    flat = chain.from_iterable(chain.from_iterable(pairs))
    data = struct.pack(f"<{4 * n}d", *flat)
    result = _call(17, n, data)
    if len(result) != 8 * n:
        raise RuntimeError("Invalid distance count")
    return list(struct.unpack(f"<{n}d", result))


__all__ = ["great_circle_km"]
