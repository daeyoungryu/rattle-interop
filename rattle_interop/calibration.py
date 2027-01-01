"""Offline latency calibration for pure functions. Times are nanoseconds per call.

Only register implementations with equivalent values, errors and side effects on
a caller-defined domain. Importing this module never benchmarks or loads a worker.
"""
from math import isfinite
from statistics import median
from time import perf_counter_ns

def _validate(ns, default):
    if default not in ns or not ns:
        raise ValueError("reference missing")
    counts = {len(row) for row in ns.values()}
    if len(counts) != 1 or next(iter(counts)) not in (16, 32):
        raise ValueError("one or two complete rounds of 16 values required")
    if any(isinstance(t, bool) or not isinstance(t,(int,float)) or not isfinite(t) or t<=0
           for row in ns.values() for t in row):
        raise ValueError("invalid time")

def blocks(row):
    return [median(row[i:i+4]) for i in range(0, len(row), 4)]

def compare(ns, candidate, references):
    """Per block, compare against the fastest matched reference in that block."""
    references = tuple(references)
    if not references or candidate in references:
        raise ValueError("references must be distinct from the candidate")
    _validate(ns, candidate)
    baseline = [min(group) for group in zip(*(blocks(ns[k]) for k in references))]
    measured = blocks(ns[candidate])
    ratios = [a/b for a,b in zip(baseline, measured)]
    savings = [a-b for a,b in zip(baseline, measured)]
    return dict(min_ratio=min(ratios), min_saved_ns=min(savings),
                release_speed_gate=min(ratios)>=2 and min(savings)>=10_000_000)

def rank(ns, default, *, eligible=None, controls=(), margin=1.10):
    """For a validated shape, use the fastest stable upgrade over the default."""
    _validate(ns, default)
    if not isfinite(margin) or margin <= 1:
        raise ValueError("margin must exceed one")
    allowed = set(ns if eligible is None else eligible)
    if default not in allowed or not allowed <= set(ns):
        raise ValueError("incomplete engine set")
    scores = {k:median(v) for k,v in ns.items() if k in allowed}
    order = sorted(scores, key=lambda k:(scores[k],k!=default,k))
    controls = set(controls) | {default}
    if not controls <= allowed:
        raise ValueError("unavailable control")
    # A foreign engine must also beat the quickest equivalent host-language
    # path in EVERY block. A specialized host control must beat the original.
    chosen = default
    for k in order:
        if k == default:
            break
        reference = [default] if k in controls else controls
        if compare(ns,k,reference)['min_ratio'] >= margin:
            chosen = k
            break
    return dict(default=default, fastest=order[0], chosen=chosen,
                fastest_ns=scores[order[0]], chosen_ns=scores[chosen],
                reference_ns=scores[default], blocks=len(ns[default])//4)

def calibrate(engines, default, cases, *, equivalent=lambda a,b:a==b,
              repetitions=1, controls=(), margin=1.10, timer=perf_counter_ns):
    """Two rounds per signature. Pure callables take one workload as argument.

    cases maps a signature to a non-empty list of representative workloads.
    De/serialization belongs INSIDE the timed adapter when required by the API.
    For sub-microsecond operations use the native caller's timer and pass raw
    per-call timings to rank instead. Enforce boundary/error parity separately.
    """
    if default not in engines or not isinstance(repetitions,int) or repetitions<1:
        raise ValueError("bad reference or repetition count")
    result = {}
    for key, examples in cases.items():
        examples = tuple(examples)
        if not examples:
            raise ValueError("empty signature")
        expected = [engines[default](x) for x in examples]
        times = {name:[] for name in engines}
        names = list(engines)
        for run in range(2):
            for name,fn in engines.items():
                for x,ref in zip(examples,expected):
                    if not equivalent(fn(x),ref):
                        raise ValueError((key,name,"output mismatch before timing"))
            for i in range(16):
                j = (i+run) % len(names)
                order = names[j:]+names[:j]
                if run:
                    order.reverse()
                pos = (i+run) % len(examples)
                x = examples[pos]
                for name in order:
                    fn = engines[name]
                    total = 0
                    for _ in range(repetitions):
                        start = timer()
                        value = fn(x)
                        total += timer()-start
                        if not equivalent(value,expected[pos]):
                            raise ValueError((key,name,"output mismatch during timing"))
                        del value
                    times[name].append(total/repetitions)
        result[key] = dict(rank(times,default,controls=controls,margin=margin),ns=times)
    return result

class Router:
    """Bind calibrated shapes to a local table. Unsupported shapes use the original."""
    def __init__(self, engines, default, profile, signature, in_domain):
        self.original = engines[default]
        self.signature = signature
        self.in_domain = in_domain
        self.routes = {}
        for key, row in profile.items():
            if row.get('default') != default or row.get('blocks')!=8:
                continue
            self.routes[key] = engines.get(row['chosen'],self.original)

    def __call__(self, value):
        if self.in_domain(value):
            return self.routes.get(self.signature(value), self.original)(value)
        return self.original(value)

def bind(engines, default, profile, signature, in_domain):
    """Avoid a dispatcher entirely when all approved shapes use the original."""
    route=Router(engines,default,profile,signature,in_domain)
    return route if any(f is not route.original for f in route.routes.values()) else route.original
