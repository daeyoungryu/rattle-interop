PYTHON ?= python3
JNI_INCLUDES ?= -I$(JAVA_HOME)/include -I$(JAVA_HOME)/include/linux
COMMON = -Wall -Wextra -Werror -O2
PSQUARE_LIB = -Lbuild -lpsquare11 -Wl,-rpath,'$$ORIGIN'
.PHONY: rust rattle native check java
rust:
	$(PYTHON) build.py rust
rattle:
	$(PYTHON) build.py rattle
native: rust
	rustc --edition=2021 smoke.rs --extern psquare11=build/libpsquare11.rlib -o build/smoke-rs
	build/smoke-rs
	$(CC) -std=c11 $(COMMON) smoke.c $(PSQUARE_LIB) -o build/smoke-c
	build/smoke-c
	$(CXX) -std=c++17 $(COMMON) -x c++ smoke.c $(PSQUARE_LIB) -o build/smoke-cpp
	build/smoke-cpp
java: rust
	javac -d build -h build PSquare11.java Smoke.java
	$(CC) -std=c11 $(COMMON) -fPIC -shared -Ibuild $(JNI_INCLUDES) psquare_jni.c $(PSQUARE_LIB) -o build/libpsquare11jni.so
	java -Xcheck:jni -cp build -Djava.library.path=build Smoke
check: native java rattle
	$(PYTHON) test_psquare.py
