#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
cd .deps/nervina-dex
unset CARGO_TARGET_DIR
target=riscv64imac-unknown-none-elf
export TARGET_CC=clang TARGET_AR=llvm-ar
export CFLAGS_riscv64imac_unknown_none_elf="-Wno-unknown-warning-option -Wno-unused-command-line-argument -march=rv64imac -mabi=lp64"
cargo +nightly-2023-12-04 build --locked --release --target "$target" -p dex-lock -p sudt
mkdir -p build/release "$root/target"
cp "target/$target/release/"{dex-lock,sudt} build/release/
sha256sum build/release/{dex-lock,sudt}
CAPSULE_TEST_ENV=release cargo +1.97.1 test --locked -p tests
cp build/release/dex-lock "$root/target/dex-lock"
