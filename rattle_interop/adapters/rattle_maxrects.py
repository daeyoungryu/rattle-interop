"""Single-bin MaxRects packing with optional rotation."""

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
    path = os.getenv("RATTLE_MAXRECTS_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_maxrects_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-maxrects").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_MAXRECTS_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_PLACEMENT = struct.Struct("<4I")


def _dimension(value: int) -> int:
    if type(value) is not int or not 1 <= value <= 32767:
        raise ValueError("Dimensions must be integers between 1 and 32767")
    return value


def pack_rectangles(
    width: int,
    height: int,
    rectangles: Iterable[tuple[int, int]],
    *,
    rotation: bool = True,
) -> list[tuple[int, int, int, int] | None]:
    """Return (x, y, width, height) or None per input, in insertion order.

    Place up to 4096 rectangles into one bin, using a bottom-left origin.
    Rejections consume no space. All dimensions are integers in 1..32767.
    Rotation permits a quarter turn, with ties favoring the original orientation.
    """
    _dimension(width)
    _dimension(height)
    if type(rotation) is not bool:
        raise ValueError("rotation must be a bool")
    words: list[int] = []
    for item in rectangles:
        if len(words) >= 8192:
            raise ValueError("At most 4096 rectangles per bin")
        try:
            w, h = item
        except (TypeError, ValueError) as exc:
            raise ValueError("Each rectangle needs exactly two dimensions") from exc
        words.extend((_dimension(w), _dimension(h)))
    if not words:
        return []
    request = bytearray(struct.pack("<6I", 3, 3, len(words), width, height, rotation))
    request.extend(struct.pack(f"<{len(words)}I", *words))
    result = _send(request)
    if len(result) != len(words) // 2 * _PLACEMENT.size:
        raise RuntimeError("Wrong packing result size from Rattle worker")
    return [
        None if record == (0, 0, 0, 0) else record
        for record in _PLACEMENT.iter_unpack(result)
    ]


__all__ = ["pack_rectangles"]
