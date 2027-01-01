"""Batch Levenshtein distance on Unicode strings."""

from __future__ import annotations

import os
import struct
import subprocess
from collections.abc import Iterable
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_EDIT_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_edit_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-edit").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_EDIT_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_HEADER = struct.Struct("<III")


def _scores(request: bytearray, count: int) -> list[int]:
    try:
        raw = _send(request)
    except InvalidInput as exc:
        raise ValueError("Invalid record") from exc
    if len(raw) != count * 4:
        raise RuntimeError("Unexpected score count")
    return list(struct.unpack(f"<{count}I", raw))


def edit_distance_batch(pairs: Iterable[tuple[str, str]]) -> list[int]:
    """Unit-cost Levenshtein distances on code points, without transpositions."""
    request = bytearray()
    count = 0
    cells = 0
    for a, b in pairs:
        if not isinstance(a, str) or not isinstance(b, str):
            raise TypeError("Expected string pairs")
        n, m = len(a), len(b)
        if max(n, m) > 4096:
            raise ValueError("At most 4096 code points per string")
        cells += n * m
        if cells > 128 * 1024 * 1024:
            raise ValueError("Split the batch to reduce edit distance work")
        if len(request) + _HEADER.size + 4 * (n + m) > _MAX_BYTES:
            raise ValueError("Edit batch exceeds 16 MiB")
        request.extend(_HEADER.pack(11, n, m))
        request.extend(a.encode("utf-32-le", "surrogatepass"))
        request.extend(b.encode("utf-32-le", "surrogatepass"))
        count += 1
    return _scores(request, count)


__all__ = ["edit_distance_batch"]
