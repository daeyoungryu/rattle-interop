"""Offline engine selection with a second pass through the actual dispatcher.

Use only pure, interchangeable callables and representative inputs. Supply a
domain predicate, an exact shape key and a boundary comparison for each engine.
The route is local to one process. No profile is installed or loaded on import.
"""
from time import perf_counter_ns
from .calibration import compare, Router


def _measure(calls, cases, expected, equivalent, count):
    ns = {name: [] for name in calls}
    names = list(calls)
    for step in range(-1, count):
        idx = (step % len(names))
        order = names[idx:] + names[:idx]
        if (step // len(names)) % 2:
            order.reverse()
        j = step % len(cases)
        value = cases[j]
        for name in order:
            fn = calls[name]
            start = perf_counter_ns()
            output = fn(value)
            elapsed = perf_counter_ns() - start
            if not equivalent(output, expected[j]):
                raise ValueError(f"output mismatch for {name}")
            if step >= 0:
                ns[name].append(elapsed)
            del output
    return ns


def _passes(times, name, references, small):
    gain = compare(times, name, references)
    return gain["min_ratio"] >= 1.10 if small else gain["release_speed_gate"]


def _choose(times, default, controls, small):
    # Try every eligible engine. An unstable fastest median must not mask a
    # runner-up that beats the reference consistently.
    from statistics import median
    for name in sorted(times, key=lambda k: (median(times[k]), k != default, k)):
        if name == default:
            break
        refs = [default] if name in controls else controls
        if _passes(times, name, refs, small):
            return name
    return default


def fit(engines, original, cases, *, signature, in_domain, boundaries,
        small=(), controls=(), equivalent=lambda a, b: a == b):
    """Return (dispatch, audit) for a caller's validated workloads.

    cases maps shape keys to sequences of workloads. A workload is one
    argument, e.g. a tuple. boundaries(name, callable) must return True only
    if that callable passed the caller's comparison of boundary and error
    behavior. Failed alternatives are removed. Any output mismatch aborts.
    Include conversion, copy and cleanup in each callable. A signature should
    encode distribution where relevant, not merely the number of elements.
    """
    funcs = dict(engines)
    small, controls = set(small), set(controls) | {original}
    cases = {key: tuple(group) for key, group in cases.items()}
    if not controls <= funcs.keys() or not small <= cases.keys() or not cases:
        raise ValueError("unknown control, unknown small key or no cases")
    if "__dispatch__" in funcs or not all(isinstance(k, str) for k in funcs):
        raise ValueError("use string engine names except __dispatch__")
    if not all(callable(f) for f in funcs.values()):
        raise TypeError("callable required")
    accepted = {k: f for k, f in funcs.items() if boundaries(k, f) is True}
    if not controls <= accepted.keys():
        raise ValueError("a required control failed boundary checks")
    records = {}
    for key, group in cases.items():
        group = tuple(group)
        if not group or not all(in_domain(x) and signature(x) == key for x in group):
            raise ValueError("input outside its declared shape")
        expected = [accepted[original](x) for x in group]
        for name, fn in accepted.items():
            for x, ref in zip(group, expected):
                if not equivalent(fn(x), ref):
                    raise ValueError(f"output mismatch before timing for {name}")
        tiny = key in small
        count = 32 if tiny else 16
        times = _measure(accepted, group, expected, equivalent, count)
        proposed = _choose(times, original, controls, tiny)
        row = dict(default=original, proposed=proposed, chosen=original,
                   samples=count, ns=times, replay={}, excluded=sorted(funcs.keys()-accepted.keys()))
        records[key] = row
    # This is a private, temporary route table. Recorded samples distinguish
    # four-block trials from the eight-block small cases.
    trial = Router(accepted, original, {}, signature, in_domain)
    trial.routes = {key: accepted[row["proposed"]] for key, row in records.items()}
    for key, row in records.items():
        name = row["proposed"]
        if name == original:
            continue
        refs = [original] if name in controls else sorted(controls)
        group = tuple(cases[key])
        expected = [accepted[original](x) for x in group]
        calls = {k: accepted[k] for k in refs}
        calls["__dispatch__"] = trial
        row["replay"] = _measure(calls, group, expected, equivalent, row["samples"])
        if _passes(row["replay"], "__dispatch__", refs, key in small):
            row["chosen"] = name
    trial.routes = {key: accepted[row["chosen"]] for key, row in records.items()}
    if all(f is trial.original for f in trial.routes.values()):
        return trial.original, records
    return trial, records
