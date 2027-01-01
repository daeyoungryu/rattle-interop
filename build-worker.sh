#!/bin/sh
set -eu
cd "$(dirname "$0")"
test -x "$(command -v rattle-run)"
rtroot=$(dirname "$(dirname "$(readlink -f "$(command -v rattle-run)")")")
test "$(head -n 1 "$rtroot/UPSTREAM_COMMIT")" = 3237c1496bb7566637d2bacf51c67d8c984d4e56
test "$(sha256sum "$rtroot/bin/rattle" | cut -d' ' -f1)" = f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
mkdir -p build
stage=$(mktemp -d "$PWD/build/worker-build.XXXXXXXX")
cp -R text-worker "$stage/project"
cp src/core_ops.rs "$stage/project/src/core_ops.rs"
RATTLE_HOME="$rtroot" XDG_CACHE_HOME="$stage/cache" rattle-run --name text_scores --release --proved --threads 4 --build-only -o "$stage/worker" "$stage/project"
install -m 755 "$stage/worker" build/tc-rattle
