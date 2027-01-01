# rattle-knapsack native bindings

Run these commands from this directory. The Rust library runs in the caller process. Its tests require a C11 compiler, C++17, Rust 1.90, Python 3.10+ and a JDK on 64-bit Linux. Cargo resolves its dependencies using the supplied lock file.

~~~sh
cargo build --release --locked
python3 verify.py
~~~

## Rattle worker option

Follow the [installation guide](../../README.md) first. The worker feature starts a separate process per nonempty call. Keep the absolute executable path in trusted deployment configuration. A failure is reported to the caller. Check the original package for the limited scope of its proof obligations. These do not cover the bindings.

~~~sh
python3 -m rattle_interop build knapsack -b rattle
export RATTLE_KNAPSACK_WORKER="$(python3 -m rattle_interop path knapsack -b rattle)"
CARGO_TARGET_DIR=target-worker cargo build --release --locked --features rattle-worker
CARGO_TARGET_DIR=target-worker python3 verify.py --worker "$RATTLE_KNAPSACK_WORKER"
~~~

Use the matching library directory for each build. The commands below assume the default in-process build.

## JSON requests

Send one UTF-8 object per call. Select the package, optional method and positional arguments. The response is a JSON value. Maximum JSON request size is 16 MiB, with the smaller algorithm limits from the [upstream package](https://github.com/daeyoungryu/rattle-knapsack). The binary API takes the same request as the Rattle worker. See the [Python adapter](../../rattle_interop/adapters/rattle_knapsack.py) for the byte layout. JSON arrays preserve order. Consult the example for the result shape.

~~~json
{"package":"knapsack","args":[[3,4,5],[4,5,7],8]}
~~~

Expected result

~~~json
[11,[0,2]]
~~~

## Link with your application

* Rust applications can depend on this directory as a Cargo path dependency using package name rattle-knapsack-interop. Call rattle_knapsack::json(request.as_bytes()) or rattle_knapsack::call(packet).
* C applications include rattle_knapsack.h and link with -Ltarget/release -lrattle_knapsack. Pass mode 1 to rattle_knapsack_invoke for JSON or 0 for binary data. Release the returned buffer with rattle_knapsack_free.
* C++ applications include rattle_knapsack.hpp. Use rattle_knapsack::json(request) or rattle_knapsack::call(packet). Both return an owning std::string and throw on error.
* Java applications import org.rattle.knapsack.RattleKnapsack. Call RattleKnapsack.json(request) or RattleKnapsack.call(packet). Compile and package the class as shown below. Set -Djava.library.path to the absolute directory containing the matching native library at launch.

~~~sh
mkdir -p classes
javac -encoding UTF-8 -d classes RattleKnapsack.java
jar --create --file rattle-knapsack.jar -C classes .
~~~

For a complete working example in each language, see verify.py. Keep Cargo.lock with this crate. No external service or API key is required.
