# Fresh-stream percentile estimates

This checkout-only extension computes the final estimate of one fresh stream.
It preserves the update convention of [psquare 1.1](https://pypi.org/project/psquare/1.1/).
In that version the fifth observation participates in initialization and then
the first update. This convention affects the result. For fewer than three
samples the result is NaN. With three or four samples it is the third value in
input order. The result is an estimate. It can differ from a sorted quantile.

No external Python package, data file or precompiled executable is bundled.
Use a checkout of this repository. The ordinary wheel excludes this extension.

## Python callers

From this directory, use Python 3.10+ and the [pinned Linux toolchain](../../README.md#build-with-rattle).
Build only the engine you plan to run. Rust 1.90 also builds a C-compatible
shared library and a Rust library.

~~~sh
python3 build.py rattle
python3 build.py rust
python3 test_psquare.py
~~~

~~~python
from psquare_v11 import estimate
values = [2,9,3,7,6,7,8,9,11,10,14]
assert estimate(values, 50, backend="rattle") == 7.6875
assert estimate(values, 50, backend="native") == 7.6875
~~~

Choose "rattle" for the checked executable, "rust" for the comparison process,
or "native" for the in-process Rust library. Pass up to one million finite
binary64 observations of absolute value at most 1e100 and a percentile in
the closed interval 0..100. The adapter accepts a list or tuple of built-in
numbers, converts them to binary64 and rejects booleans. Signed zeros are
treated as equal. It builds a fresh estimate for each call. Persistence,
partial-state updates and arbitrary numeric objects are outside the API.

## Native callers

Use make native for the [Rust](smoke.rs), [C and C++](smoke.c) examples.
The [C header](rattle_psquare.h) documents memory ownership and status codes.
Set JAVA_HOME to a JDK 17+ and run make java for the [JNI example](Smoke.java).
Keep the input array unchanged until the call returns. The Java class uses
the package dev.rattleinterop. Run make check for the combined test.
These are interoperability examples. The timing comparison used Python callers.

## Evidence and limits

The two functions in [main.rt](main.rt) have eleven checked postconditions
for choosing a rank movement and adjusting the index. They assume the caller
computes the inputs to those functions. Floating-point interpolation,
the estimator as a whole, input conversion, memory ownership and bindings are
outside those proofs. The native Rust library uses the same arithmetic with
annotations removed. It does not inherit a whole-program proof.

On one shared Linux x86-64 host, the 32,768-sample tests covered deterministic
random values at p95, repeated values at p50 and ascending integers at p99.
Each of 16 calls per implementation included the caller conversion and the
selected process or library. Across all four-sample blocks the Rattle worker
achieved at least 3.76x and saved over 14 ms compared with the faster of the
upstream loop and a list-based Python specialization. In-process Rust had
lower median latency. For 8 inputs, starting a new process lost to local Python.
Do not infer a cross-over point for other inputs or machines.
[Measure the caller](../../docs/ROUTING.md) before selecting an engine.

To check the unchanged Rattle build and each intentionally contradicted
condition in a temporary copy, run python3 check_proofs.py.
