"""Fresh-stream percentile estimate with psquare 1.1 initialization semantics."""
import array
import ctypes
import functools
from pathlib import Path
import struct
import subprocess
import sys

_BUILD = Path(__file__).resolve().parent / "build"
_LIMIT = 1_000_000


@functools.lru_cache(maxsize=2)
def _native(once):
    lib = ctypes.CDLL(str(_BUILD / "libpsquare11.so"))
    fn = lib.rattle_psquare_once if once else lib.rattle_psquare_v11
    ptr = ctypes.POINTER(ctypes.c_double)
    fn.argtypes = [ptr, ctypes.c_size_t, ctypes.c_double, ptr]
    fn.restype = ctypes.c_int
    return fn


def estimate(values, percentile=50, *, backend="rattle"):
    """Return the final scalar for a fresh stream. No state is retained."""
    return _estimate(values, percentile, backend, False)


def estimate_once(values, percentile=50, *, backend="rattle"):
    """Use rfrenoy/psquare revision 8424770. Updates start at sample six."""
    return _estimate(values, percentile, backend, True)


def _estimate(values, percentile, backend, once):
    if backend not in ("rattle", "rust", "native"):
        raise ValueError("choose rattle, rust or native")
    if type(values) not in (list, tuple):
        raise TypeError("expected a list or tuple")
    if len(values) > _LIMIT:
        raise ValueError("at most one million observations")
    if type(percentile) not in (int, float) or not 0 <= percentile <= 100:
        raise ValueError("percentile must be between 0 and 100")
    if any(type(x) not in (int, float) for x in values):
        raise TypeError("use built-in floats or integers")
    try:
        data = array.array("d", values)
    except OverflowError as exc:
        raise ValueError("sample outside the accepted range") from exc
    if data.itemsize != 8:
        raise RuntimeError("requires binary64 doubles")
    if backend == "native":
        arg = (ctypes.c_double * len(data)).from_buffer(data)
        result = ctypes.c_double()
        rc = _native(once)(arg, len(data), percentile, ctypes.byref(result))
        if rc:
            raise ValueError("value outside the accepted range")
        return result.value
    if sys.byteorder == "big":
        data.byteswap()
    cmd = [str(_BUILD / backend)]
    if once:
        cmd.append("--init-once")
    run = subprocess.run(cmd,
                         input=struct.pack("<d", percentile) + data.tobytes(),
                         capture_output=True, timeout=60)
    if run.returncode == 2:
        raise ValueError("value outside the accepted range")
    run.check_returncode()
    if len(run.stdout) != 8:
        raise RuntimeError("invalid worker output")
    return struct.unpack("<d", run.stdout)[0]
