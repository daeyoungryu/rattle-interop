PYTHON ?= python3
BACKEND ?= rattle
PKGS ?= edit dtw luhn pmtiles
JNI_INCLUDES ?= -I$(JAVA_HOME)/include -I$(JAVA_HOME)/include/linux
NODE_INCLUDE ?= /usr/include/node
CARGO_FLAGS ?= --locked --release
TARGET_DIR ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)
LIB = $(abspath $(TARGET_DIR))/release/librattle_interop.a
LIBS = -ldl -lm -pthread

.PHONY: check workers test-workers native java node smoke worker-text bindings
check:
	$(PYTHON) -m rattle_interop verify
	$(PYTHON) -m unittest discover -s tests -v
	cargo test --locked

workers:
	$(PYTHON) -m rattle_interop build $(PKGS) -b $(BACKEND)

test-workers: workers
	$(PYTHON) -m rattle_interop test $(PKGS) -b $(BACKEND)

native:
	cargo build $(CARGO_FLAGS) --features rattle
	mkdir -p build

java: native
	javac -encoding UTF-8 -h build -d build bindings/java/TextScores.java examples/Smoke.java
	$(CC) -std=c11 -O3 -Wall -Wextra -Werror -fPIC -shared $(JNI_INCLUDES) -Ibuild -Iinclude bindings/java/textcores_jni.c $(LIB) $(LIBS) -o build/libtextcores_jni.so
	java -m jdk.jartool/sun.tools.jar.Main --create --file build/rattle-interop.jar -C build dev

node: native
	$(CC) -std=c11 -O3 -Wall -Wextra -Werror -fPIC -shared -I$(NODE_INCLUDE) -Iinclude bindings/node/adapter.c $(LIB) $(LIBS) -o build/bridge.node

smoke: native
	$(CC) -std=c11 -O2 -Wall -Wextra -Werror -Iinclude examples/smoke.c $(LIB) $(LIBS) -o build/smoke-c
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Iinclude examples/smoke.cpp $(LIB) $(LIBS) -o build/smoke-cpp
	build/smoke-c
	build/smoke-cpp
	cargo run $(CARGO_FLAGS) --features rattle --example portable

worker-text:
	sh build-worker.sh

bindings: java node smoke
	java -Xcheck:jni -Djava.library.path=build -cp build Smoke
	node tests/check.cjs
