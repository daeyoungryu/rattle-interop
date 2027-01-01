# Choose an engine for a measured workload

Use this optional API for pure functions. It runs offline on your own machine.
Explicit calls to a backend keep their existing behavior. No network, global
profile, cached threshold or request-time benchmark is required.

1. Provide the original, the fastest available equivalent host implementations
   and any candidate kernels. Use the same return types and error semantics.
2. Supply a domain predicate, a shape key and actual boundary checks. Include
   distribution, encoding, maximum sizes and preparation costs where relevant.
   The callback must return True. The function excludes an incompatible candidate
   and rejects a missing reference or failed control.
3. Small shapes require 32 samples and at least 1.10x speedup in **each** block
   of four. Other shapes use 16 samples, with at least 2x speedup and 10 ms
   saved in each block. The baseline is the fastest control in that block.
   A host control itself competes with the original.
4. Each proposed change must pass the same thresholds on a second measurement
   through the actual dispatcher. A failing route stays on the original.
   Unknown shapes and out-of-domain inputs call the original. Exceptions from
   an approved implementation are propagated. The audit contains raw nanoseconds.

~~~python
from rattle_interop.validated import fit

def reference(xs):
    total = 0
    for x in xs:
        total += x
    return total

def domain(xs):
    return type(xs) is list and all(type(x) is int for x in xs)

def edges(name, fn):
    return all(fn(xs) == reference(xs) for xs in ([], [0], [-1, 2], [2**64, -1]))

dispatch, audit = fit(
    {"original": reference, "builtin": sum}, "original",
    {32: [list(range(32)), [-1, 1] * 16]},
    signature=len, in_domain=domain, boundaries=edges,
    small={32}, controls={"builtin"},
)
assert dispatch(list(range(32))) == 496
assert dispatch([7, 2]) == 9
print(audit[32]["chosen"])
~~~

The cost of validating all elements can cancel a gain. This example may keep
the original. Only use checks that cover your full input contract. Match
all representative outputs and test invalid inputs before enabling a new
implementation. Recalibrate after hardware, library, build or workload changes.
The timing gate is a conservative decision rule, not a statistical test.
