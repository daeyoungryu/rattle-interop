"""Validate batches of decimal check digits with the Luhn algorithm."""

from __future__ import annotations

import os
import struct
import subprocess
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_LUHN_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_luhn_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-luhn").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_LUHN_BIN")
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


def _strings(op, items):
    if not isinstance(items, (list, tuple)):
        raise TypeError("Expected a list or tuple of strings")
    if not items:
        return b""
    if len(items) > 500_000 or sum(map(len, items)) + len(items) + 16 > _MAX_BYTES:
        raise ValueError("String batch too large")
    data = ("\n".join(items) + "\n").encode("ascii")
    if data.count(b"\n") != len(items) or b"\0" in data:
        raise ValueError("Control characters in input")
    return _call(op, len(items), data)


def valid_check_digits(items: list[str]) -> list[bool]:
    """Luhn validity of decimal strings with 1–128 ASCII digits."""
    result = _strings(18, items)
    if len(result) != len(items):
        raise RuntimeError("Invalid check digit count")
    return list(map(bool, result))


__all__ = ["valid_check_digits"]
