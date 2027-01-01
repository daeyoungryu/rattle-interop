"""Sentence-level chrF2 translation scores for Unicode text."""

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
    path = os.getenv("RATTLE_CHRF_BIN")

    if path:
        return Path(path).resolve()
    name = "_rattle_chrf_data"
    binary = Path(__file__).with_name(name) / "worker"
    if not binary.is_file():
        from importlib.metadata import distribution

        binary = Path(distribution("rattle-chrf").locate_file(name)) / "worker"
    return binary


def _send(request: bytearray) -> bytes:
    if not request:
        return b""
    binary = _engine()
    if not binary.is_file():
        raise FileNotFoundError("Install the wheel or set RATTLE_CHRF_BIN")
    run = subprocess.run(
        [str(binary)], check=False, input=request, capture_output=True, timeout=120
    )
    if run.returncode == 2:
        raise InvalidInput("Rattle worker failed with exit code 2")
    if run.returncode:
        raise RuntimeError(f"Rattle worker failed with exit code {run.returncode}")
    return run.stdout


_HEADER = struct.Struct("<III")


def chrf_batch(pairs: Iterable[tuple[str, str]]) -> list[float]:
    """Score (hypothesis, reference) pairs from 0 to 100 with SacreBLEU defaults.

    Each string has at most 4,096 code points before whitespace removal.
    Batches accept up to 100,000 pairs and 16 MiB of serialized input.
    """
    request = bytearray()
    count = 0
    for pair in pairs:
        if isinstance(pair, (str, bytes)):
            raise TypeError("Expected a pair of strings")
        hyp, ref = pair
        if not isinstance(hyp, str) or not isinstance(ref, str):
            raise TypeError("Expected a pair of strings")
        if max(len(hyp), len(ref)) > 4096:
            raise ValueError("At most 4096 code points per string")
        if count >= 100_000:
            raise ValueError("At most 100000 sentence pairs")
        a = "".join(hyp.split())
        b = "".join(ref.split())
        if len(request) + _HEADER.size + 4 * (len(a) + len(b)) > _MAX_BYTES:
            raise ValueError("Batch exceeds 16 MiB")
        request.extend(_HEADER.pack(20, len(a), len(b)))
        request.extend(a.encode("utf-32-le", "surrogatepass"))
        request.extend(b.encode("utf-32-le", "surrogatepass"))
        count += 1
    if not count:
        return []
    try:
        raw = _send(request)
    except InvalidInput as exc:
        raise ValueError("Invalid chrF input") from exc
    if len(raw) != 8 * count:
        raise RuntimeError("Unexpected chrF response size")
    return list(struct.unpack(f"<{count}d", raw))


__all__ = ["chrf_batch"]
