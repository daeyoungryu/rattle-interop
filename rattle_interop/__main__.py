"""Command line interface and a bounded, local JSON Lines bridge."""

from __future__ import annotations

import argparse
import json
import math
import sys

from . import build, invoke, worker
from .builder import CATALOG, ENGINES, EXAMPLES, backend, verify_source

LIMIT = 16 * 1024 * 1024


def number(t):
    v = float(t)
    if not math.isfinite(v):
        raise ValueError("Finite JSON numbers only")
    return v


def serve(source, target, engine):
    while line := source.readline(LIMIT + 1):
        try:
            if len(line) > LIMIT:
                while line and not line.endswith(b"\n"):
                    line = source.readline(LIMIT + 1)
                raise ValueError("Record too large")
            req = json.loads(
                line.decode("utf-8"), parse_float=number, parse_constant=number
            )
            value = invoke(req, backend=engine)
            reply = json.dumps(
                {"ok": True, "result": value}, allow_nan=False, separators=(",", ":")
            )
        except Exception as exc:
            reply = json.dumps(
                {"ok": False, "error": type(exc).__name__}, separators=(",", ":")
            )
        print(reply, file=target, flush=True)


def equal(a, b):
    if type(a) in (float, int) and type(b) in (float, int):
        if type(a) is type(b) is int:
            return a == b
        return math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-13)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(equal(x, y) for x, y in zip(a, b))
    return type(a) is type(b) and a == b


def main():
    parser = argparse.ArgumentParser(prog="rattle-interop")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("list", help="List packages and their methods")
    sub.add_parser("verify", help="Check the source snapshots offline")
    for command in ("build", "path", "demo", "test", "serve"):
        p = sub.add_parser(command)
        if command in ("build", "test"):
            p.add_argument("names", nargs="+", metavar="PACKAGE")
        elif command in ("path", "demo"):
            p.add_argument("name", choices=sorted(CATALOG), metavar="PACKAGE")
        if command == "build":
            p.add_argument("--force", action="store_true")
        if command == "demo":
            p.add_argument("--method")
        p.add_argument("--backend", "-b", choices=ENGINES)
    args = parser.parse_args()
    command = args.command
    try:
        if command in ("list", "verify"):
            for name, info in CATALOG.items():
                if command == "list":
                    print(f"{name:22s} {', '.join(info['methods'])}")
                else:
                    verify_source(name)
            if command == "verify":
                print(f"{len(CATALOG)} source pairs verified")
            return 0
        engine = backend(args.backend)
        if command == "serve":
            serve(sys.stdin.buffer, sys.stdout, engine)
            return 0
        if command == "path":
            print(worker(args.name, engine))
            return 0
        if command == "demo":
            names = {args.name}
        else:
            names = set(CATALOG) if args.names == ["all"] else set(args.names)
        if not names <= CATALOG.keys():
            parser.error("Unknown package. Use list, or use all alone.")
        if command == "build":
            for name in sorted(names):
                print(build(name, engine, force=args.force), flush=True)
            return 0
        count = 0
        for row in EXAMPLES:
            request = row["request"]
            if request["package"] not in names:
                continue
            if command == "demo" and args.method and args.method != request["method"]:
                continue
            value = invoke(request, backend=engine)
            if not equal(value, row["expected"]):
                raise RuntimeError(
                    f"Unexpected result for {request['package']}.{request['method']}"
                )
            count += 1
            if command == "demo":
                print(
                    json.dumps(
                        {"request": request, "result": value}, ensure_ascii=False
                    )
                )
        if count == 0:
            raise ValueError("No matching example")
        if command == "test":
            print(f"{engine}: {count} examples across {len(names)} packages passed")
        return 0
    except Exception as exc:
        print(f"{type(exc).__name__}: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
