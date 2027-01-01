"""Convert Excel A1 cell references and row-column pairs in batches."""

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
    path = os.getenv("RATTLE_A1_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_a1_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-a1").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_A1_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_PAIR = struct.Struct("<II")

_HEADER = struct.Struct("<III")

_BUDGET = 16 * 1024 * 1024 - _HEADER.size


def coordinates_to_tuples(addresses: list[str]) -> list[tuple[int, int]]:
    """Decode bare A1 addresses to one-based (row, column) pairs.

    Letters are case insensitive. Rows are unpadded positive decimal integers.
    Bounds are A1 through XFD1048576. No sheets, ranges or dollar signs.
    """
    if not isinstance(addresses, list):
        raise TypeError("Expected a list of addresses")
    n = len(addresses)
    if not n:
        return []
    if n > _BUDGET // 3:
        raise ValueError("Address batch exceeds 16 MiB")
    payload = "\n".join(addresses).encode("ascii")
    if len(payload) >= _BUDGET:
        raise ValueError("Address batch exceeds 16 MiB")
    if payload.count(b"\n") != n - 1:
        raise ValueError("Unexpected newline in address")
    size = len(payload) + 1
    request = bytearray(_HEADER.pack(7, (size + 3) // 4, 0))
    request.extend(payload)
    request.append(10)
    request.extend(bytes(-size % 4))
    try:
        data = _send(request)
    except InvalidInput as exc:
        raise ValueError("Expected a bare cell address in A1:XFD1048576") from exc
    if len(data) != n * _PAIR.size:
        raise RuntimeError("Invalid number of coordinates returned")
    return list(_PAIR.iter_unpack(data))


_HEADER = struct.Struct("<III")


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


def cells_to_addresses(cells: list[tuple[int, int]]) -> list[str]:
    """Zero-based (row, column) pairs to relative Excel A1 addresses."""
    if not cells:
        return []
    payload = _encode_pairs(cells)
    request = bytearray(_HEADER.pack(10, len(payload) // 4, 0))
    request.extend(payload)
    addresses = _validated(request).decode("ascii").splitlines()
    if len(addresses) != len(cells):
        raise RuntimeError("Unexpected Excel address count")
    return addresses


__all__ = ["cells_to_addresses", "coordinates_to_tuples"]
