# Rattle Interop

[한국어 안내](README-KR.md) · [37 packages and 42 methods](docs/INDEX.md) · [Example inputs and outputs](rattle_interop/examples.json) · [Verification coverage](docs/ASSURANCE.md) · [MIT](LICENSE)

Compute edit distances, merge intervals or downsample a time series locally. Build only the operations you need. This repository tracks a pinned base revision for each independent package in the [Rattle sequence metrics collection](https://github.com/daeyoungryu/rattle-seqmetrics). Each entry implements a defined subset of an algorithm or upstream API. Check the linked package for semantics, limits and proof scope before adopting it.

## Try it with Rust

Start on Linux with Python 3.10+ and Rust 1.90. The first example needs only Python, pip and rustc. No build runs during import.

~~~sh
git clone https://github.com/daeyoungryu/rattle-interop.git
cd rattle-interop
python3 -m venv .venv
. .venv/bin/activate
python -m pip install .
rattle-interop verify
rattle-interop build edit -b rust
rattle-interop demo edit -b rust
~~~

~~~python
from rattle_interop import call, client
pairs = [("kitten", "sitting"), ("서울", "서울시")]
assert call("edit", pairs, backend="rust") == [3, 1]
assert client("edit", backend="rust").edit_distance_batch(pairs) == [3, 1]
~~~

Install from a checkout as above or directly with `python -m pip install 'git+https://github.com/daeyoungryu/rattle-interop.git'`. Pin the Git revision in production. For the full catalog, install the optional NumPy dependency with `python -m pip install '.[arrays]'` in the checkout. Only lttb and pymannkendall require it.

Six workers add [local proof obligations](docs/ASSURANCE.md) to the pinned bases. For a second measurement including the dispatcher, see [choosing an engine](docs/ROUTING.md).

## Build with Rattle

The default backend is Rattle. Install [Rattle](https://github.com/anthropics/rattle) revision `3237c1496bb7566637d2bacf51c67d8c984d4e56` with a matching rattle-run and UPSTREAM_COMMIT. The tested [unofficial Linux x86-64 build](https://github.com/mikamika06/rattleup/releases/tag/rattle-3237c1496) requires AVX2. Review your toolchain before running it. The archive used for this build had SHA-256 `71fce15c5c67b74e81a5236d9e5d1a3018adb6ad7244cd82bafa6cd810b3d78f`. Set PATH to include its bin directory. RATTLE_HOME can point at the unpacked root. No compiler, executable or dictionary is bundled.

~~~sh
rattle-interop list
rattle-interop build edit dtw -b rattle
rattle-interop test edit dtw -b rattle
rattle-interop path edit -b rattle
~~~

Rattle is an experimental research preview. Keep builds limited to trusted inputs. Both builds use the same Rust-dialect bodies. Rattle runs the release build with proof checking enabled. Only declared properties, where present, are checked. The annotations do not prove the full algorithm, the adapters or their equivalence. The explicit Rust backend removes the dialect marker and local annotations and compiles with rustc and overflow checks. It performs no proof checking. There is no silent switch between these backends.

Select an engine with `-b rust` or `-b rattle`, the Python backend argument or RATTLE_INTEROP_BACKEND. Binaries live under ~/.cache/rattle-interop by catalog, platform and backend. Set RATTLE_INTEROP_HOME to an absolute private directory to change this. Rebuild with `--force` after a compiler change. Use a trusted, locally owned cache and build one copy of each worker at a time.

## Call from another language

| Interface | Coverage | Requirements at runtime |
|---|---|---|
| Python call or local JSON Lines | All 42 methods | Python and a built worker, plus NumPy for two packages |
| Node.js / TypeScript call | Same catalog via a synchronous Python subprocess | Node 18+, Python and the worker |
| Rust [Client](src/client.rs) | Raw worker packets and four typed helpers | Built workers |
| Rust and [C](include/portable.h) | DTW, UTF-8 edit distance, Luhn and tile IDs | Compiled native library |
| [C](include/text_core.h), [C++](include/text_core.hpp), [Java](bindings/java/TextScores.java) | Edit and two LCS scores | Native Rust library or a local text worker |
| [Node-API](bindings/node/index.cjs) distance | UTF-16 edit distance | Compiled bridge, optional text worker |
| [Ten standalone bindings](native) | Per-package Rust, C, C++ and Java APIs | Built library and optionally the matching Rattle worker |

### JSON Lines

~~~sh
printf '%s\n' '{"package":"edit","args":[[["kitten","sitting"]]]}' | rattle-interop serve -b rust
# {"ok":true,"result":[3]}
~~~

Keep the local adapter open for multiple newline-delimited requests. Pass a package, an optional method name and an array of positional arguments. Each input line is limited to 16 MiB. A worker can impose a smaller bound. Expect one response per line with either result or an error class. Calls are synchronous and may start a worker process for each batch. This interface does not listen on a network port.

Use the [examples](rattle_interop/examples.json) as the wire contract. Dates use ISO strings. Byte sequences have a hex field. Tile IDs are decimal strings to preserve wide integers. Infinite thresholds and scores use strings. Supply your own word costs. When original Python types are preferable, use `client("edit", backend="rust").edit_distance_batch(pairs)` after importing client.

~~~js
const {call} = require('./');
console.log(call('edit', [[['kitten', 'sitting']]], {backend:'rust'}));
~~~

### Native builds

Use a Linux toolchain with Cargo, make, C11 and C++17. Set JAVA_HOME for JDK 17+ and NODE_INCLUDE for the directory containing node_api.h. Rust and C can run without Python. Use the [examples](examples) for linker flags and call conventions together with the [Makefile](Makefile).

~~~sh
make check
make smoke
make bindings NODE_INCLUDE=/usr/include/node
# Optional Rattle path for text scoring
make worker-text
export TC_RATTLE="$PWD/build/tc-rattle"
java -Xcheck:jni -Djava.library.path=build -cp build Smoke with-worker
node tests/check.cjs
~~~

The text bridge accepts up to 8192 units per input. Bytes, UTF-16 units and Unicode code points can give different scores. For example, an emoji can take two UTF-16 units. Select the correct metric for your application. Native text distance defaults to Rust in Node. Pass 'rattle' as the third argument to use TC_RATTLE. The optional Kotlin example calls the JVM API.

For the standalone libraries, see [knapsack](native/knapsack/README.md) or pick another entry in the index. Use the Cargo lock files for JNI and JSON dependencies. Keep all executable and library paths in trusted deployment configuration. Follow header contracts for pointers, ownership and buffer sizes. Run untrusted workloads in a separate resource-limited process.

## Additional streaming kernel

The [P² estimator](accelerators/psquare) matches the final value for a fresh psquare 1.1 stream in its supported domain. It is a separate checkout-only extension with Rust, Rattle, Python, C, C++ and Java examples. It is excluded from the 37-package catalog and its proof counts.

## Validate and choose a backend

~~~sh
python -m pip install '.[arrays]'
make test-workers PKGS=all BACKEND=rust
make test-workers PKGS=all BACKEND=rattle
make check
~~~

These tests cover examples, selected boundary conditions and native oracles. The tested host was Linux x86-64. Other operating systems and CPU architectures need verification. To compare latency, include serialization and process startup and use representative small and large batches. The optional [calibration module](rattle_interop/calibration.py) can test equivalent local callables on your data and choose by input shape. See the [routing tests](tests/test_calibration.py). Unknown shapes keep the original implementation. No global crossover threshold is assumed.
