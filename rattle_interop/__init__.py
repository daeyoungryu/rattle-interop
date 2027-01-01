"""One local call interface for the independent Rattle packages."""

from __future__ import annotations

import datetime
import functools
import importlib.util
import math
import subprocess
import sys

from .builder import CATALOG, build, verify_source, worker
from .builder import backend as _backend

__all__ = ["build", "call", "client", "invoke", "packages", "worker"]
__version__ = "0.1.0"


def packages() -> tuple[str, ...]:
    return tuple(CATALOG)


@functools.lru_cache(maxsize=74)
def _client(name, engine, binary, stamp):
    _, adapter = verify_source(name)
    module = "_interop_" + engine + "_" + adapter.stem + "_" + stamp[:12]
    spec = importlib.util.spec_from_file_location(module, adapter)
    obj = importlib.util.module_from_spec(spec)
    sys.modules[module] = obj
    try:
        spec.loader.exec_module(obj)
    except BaseException:
        sys.modules.pop(module, None)
        raise

    def execute(payload):
        result = subprocess.run(
            [str(binary)], input=payload, capture_output=True, timeout=60
        )
        if result.returncode == 2:
            raise ValueError(f"{name} rejected the input")
        result.check_returncode()
        return result.stdout

    if hasattr(obj, "_engine"):
        obj._engine = lambda: binary
    elif hasattr(obj, "_execute"):
        obj._execute = execute
    else:
        raise RuntimeError(f"Unsupported adapter for {name}")
    return obj


def client(name: str, *, backend=None):
    """Return a package module with its original Python types and entry points."""
    engine = _backend(backend)
    binary = worker(name, engine)
    return _client(
        name, engine, binary, binary.with_suffix(".sha256").read_text().strip()
    )


def _json_value(value):
    if isinstance(value, bytes):
        return {"hex": value.hex()}
    if isinstance(value, datetime.date):
        return value.isoformat()
    if hasattr(value, "tolist"):
        return _json_value(value.tolist())
    if isinstance(value, (set, frozenset)):
        value = sorted(value)
    if isinstance(value, (tuple, list)):
        return [_json_value(x) for x in value]
    if isinstance(value, dict):
        return {str(k): _json_value(v) for k, v in value.items()}
    if isinstance(value, float) and not math.isfinite(value):
        return str(value)
    if isinstance(value, int) and abs(value) > 2**53 - 1:
        return str(value)
    return value


def call(name: str, *args, method=None, backend=None):
    """Call a catalog method with JSON-style values. Return a JSON-compatible result."""
    if not isinstance(name, str) or name not in CATALOG:
        raise ValueError("Unknown package")
    methods = CATALOG[name]["methods"]
    if method is None:
        method = methods[0]
    if method not in methods:
        raise ValueError(f"Unknown method for {name}")
    mod = client(name, backend=backend)
    if name == "bm25":
        corpus, queries = args
        return _json_value(mod.BM25Index(corpus).scores(queries))
    if name == "wordninja":
        costs, text = args
        return _json_value(mod.Segmenter(costs).split(text))
    if name == "dag":
        (graph,) = args
        if not isinstance(graph, list) or any(
            not isinstance(row, list) or any(type(v) is not int for v in row)
            for row in graph
        ):
            raise ValueError("Expected a list of prerequisite lists")
        args = ({i: set(row) for i, row in enumerate(graph)},)
    if name == "cron":
        (pairs,) = args
        args = ([(e, datetime.datetime.fromisoformat(t)) for e, t in pairs],)
    if name in ("lttb", "pymannkendall"):
        import numpy as np

        args = (np.asarray(args[0], dtype="float64"), *args[1:])
    result = getattr(mod, method)(*args)
    if name == "pmtiles":
        return [str(x) for x in result]
    return _json_value(result)


def invoke(request: dict, *, backend=None):
    """The backend is host configuration. Requests can only select public methods."""
    if (
        not isinstance(request, dict)
        or set(request) - {"package", "method", "args"}
        or not isinstance(request.get("args"), list)
        or "package" not in request
    ):
        raise ValueError("Expected package, optional method, and an args array")
    return call(
        request["package"],
        *request["args"],
        method=request.get("method"),
        backend=backend,
    )
