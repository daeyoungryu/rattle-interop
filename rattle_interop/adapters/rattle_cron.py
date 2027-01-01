"""Evaluate numeric five-field schedules at explicit datetimes."""

from __future__ import annotations

import os
import struct
import subprocess
from collections.abc import Iterable
from datetime import datetime
from pathlib import Path

_MAX_BYTES = 16 * 1024 * 1024


class InvalidInput(RuntimeError):
    """An input record failed validation in the worker."""


def _engine() -> Path:
    path = os.getenv("RATTLE_CRON_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_cron_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-cron").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_CRON_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_ROW = struct.Struct("<6I")


def cron_matches(data: Iterable[tuple[str, datetime]]) -> list[bool]:
    """Return one flag per (schedule, datetime) pair, in order.

    Use wall-clock fields as supplied. Ignore seconds and microseconds.
    Invalid expressions reject the entire batch.
    """
    table = bytearray(12)
    ids: dict[str, int] = {}
    rows = bytearray()
    for schedule, dt in data:
        if not isinstance(schedule, str) or not isinstance(dt, datetime):
            raise TypeError("Expected (str, datetime) pairs")
        if not 9 <= len(schedule) <= 128 or not schedule.isascii():
            raise ValueError("Expected 9 to 128 ASCII characters per schedule")
        idx = ids.get(schedule)
        if idx is None:
            idx = len(ids)
            if idx >= 65_536:
                raise ValueError("At most 65,536 distinct schedules")
            ids[schedule] = idx
            table.extend(struct.pack("<I", len(schedule)))
            table.extend(schedule.encode("utf-32-le"))
        if (
            len(rows) >= 500_000 * _ROW.size
            or len(table) + len(rows) + _ROW.size > _MAX_BYTES
        ):
            raise ValueError("Split batches larger than 500,000 pairs or 16 MiB")
        rows.extend(
            _ROW.pack(idx, dt.minute, dt.hour, dt.day, dt.month, dt.isoweekday() % 7)
        )
    if not rows:
        return []
    struct.pack_into("<III", table, 0, 21, len(table) // 4 - 3, len(rows) // 4)
    table.extend(rows)
    try:
        flags = _send(table)
    except InvalidInput as exc:
        raise ValueError("Invalid numeric cron expression") from exc
    if len(flags) != len(rows) // _ROW.size or flags.count(0) + flags.count(1) != len(
        flags
    ):
        raise RuntimeError("Unexpected schedule response")
    return list(map(bool, flags))


__all__ = ["cron_matches"]
