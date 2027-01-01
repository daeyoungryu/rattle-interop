"""Count triangles per vertex in simple undirected graphs."""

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
    path = os.getenv("RATTLE_TRIANGLES_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_triangles_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-triangles").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_TRIANGLES_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


def _validated(request: bytearray) -> bytes:
    try:
        return _send(request)
    except InvalidInput as exc:
        raise ValueError("Invalid input for worker") from exc


def _encode_pairs(items: list[tuple[int, int]]) -> bytes:
    if len(items) > 1_000_000:
        raise ValueError("At most one million pairs")
    if any(len(item) != 2 for item in items):
        raise ValueError("Expected pairs")
    try:
        return struct.pack(f"<{2 * len(items)}I", *chain.from_iterable(items))
    except (struct.error, OverflowError) as exc:
        raise ValueError("Expected pairs of unsigned integers") from exc


def triangle_counts(n: int, edges: list[tuple[int, int]]) -> dict[int, int]:
    """Triangles per node of a simple undirected graph on vertices 0 through n-1."""
    if type(n) is not int or not 0 <= n <= 65536:
        raise ValueError("Expected 0 to 65536 nodes")
    payload = _encode_pairs(edges)
    request = bytearray(struct.pack("<IIII", 8, 1, len(payload) // 4, n))
    request.extend(payload)
    answer = _validated(request)
    if len(answer) != 4 * n:
        raise RuntimeError("Unexpected triangle count length")
    return dict(enumerate(struct.unpack(f"<{n}I", answer)))


__all__ = ["triangle_counts"]
