"""Discrete Fréchet distances for integer and floating-point paths."""

from __future__ import annotations

import math
import os
import struct
import subprocess
from collections.abc import Iterable, Sequence
from itertools import chain
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_FRECHET_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_frechet_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-frechet").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_FRECHET_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_LIMIT = 4096

_HEADER = struct.Struct("<III")

Curve = Sequence[tuple[int, int]]


def _counts(request: bytearray, count: int) -> tuple[int, ...]:
    result = _send(request)
    if len(result) != 4 * count:
        raise RuntimeError("Wrong result size from Rattle worker")
    return struct.unpack(f"<{count}I", result)


def _header(request: bytearray, op: int, n: int, m: int) -> None:
    if max(n, m) > (_LIMIT * 2 if op == 2 else _LIMIT):
        raise ValueError("At most 4096 items per sequence")
    if len(request) + _HEADER.size + 4 * (n + m) > _MAX_BYTES:
        raise ValueError("Request exceeds 16 MiB, use smaller batches")
    request.extend(_HEADER.pack(op, n, m))


def _curve(request: bytearray, path: Curve) -> None:
    words = []
    for x, y in path:
        if (
            type(x) is not int
            or type(y) is not int
            or not -20000 <= x <= 20000
            or not -20000 <= y <= 20000
        ):
            raise ValueError("Use integer coordinates in [-20000, 20000]")
        words.extend((x + 20000, y + 20000))
    request.extend(struct.pack(f"<{len(path) * 2}I", *words))


def frechet_batch(pairs: Iterable[tuple[Curve, Curve]]) -> list[float]:
    """Discrete Euclidean Frechet distance for equal-length integer 2D paths."""
    request = bytearray()
    count = 0
    for a, b in pairs:
        if len(a) < 2 or len(a) != len(b):
            raise ValueError("Paths must have equal length and at least two points")
        _header(request, 2, 2 * len(a), 2 * len(b))
        _curve(request, a)
        _curve(request, b)
        count += 1
    return [math.sqrt(v) for v in _counts(request, count)]


_HEADER = struct.Struct("<III")

_TRACK = struct.Struct("<d")

Path2D = Sequence[tuple[float, float]]


def _validated(request: bytearray) -> bytes:
    try:
        return _send(request)
    except InvalidInput as exc:
        raise ValueError("Invalid input for worker") from exc


def frechet_tracks_batch(pairs: Iterable[tuple[Path2D, Path2D]]) -> list[float]:
    """Discrete Frechet for unequal 2D paths and subpixel positions, in input units."""
    request = bytearray()
    count = 0
    for a, b in pairs:
        n, m = len(a), len(b)
        if min(n, m) < 2 or max(n, m) > 4096:
            raise ValueError("Expected 2 to 4096 two-dimensional points per path")
        if len(request) + 12 + 16 * (n + m) > _MAX_BYTES:
            raise ValueError("Path batch exceeds 16 MiB")
        request.extend(_HEADER.pack(5, 4 * n, 4 * m))
        for path in (a, b):
            if any(len(point) != 2 for point in path):
                raise ValueError("Expected two coordinates per point")
            try:
                request.extend(
                    struct.pack(f"<{2 * len(path)}d", *chain.from_iterable(path))
                )
            except (OverflowError, struct.error) as exc:
                raise ValueError("Expected real-valued 2D coordinates") from exc
        count += 1
    raw = _validated(request)
    if len(raw) != _TRACK.size * count:
        raise RuntimeError("Unexpected number of distances")
    return [math.sqrt(val) for (val,) in _TRACK.iter_unpack(raw)]


__all__ = ["frechet_batch", "frechet_tracks_batch"]
