#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/reference.sh
cargo run --locked
cargo run --locked --example cellc -- gen-builder --metadata target/artifacts/native.elf.meta.json --target typescript -o target/native-sdk
node scripts/native.mjs
cargo test --locked --tests -- --test-threads=1

# The upstream Loader selects the directory by CAPSULE_TEST_ENV.
# Keep its original release ELF intact for paired replay.
root=$PWD
(
  cd .deps/nervina-dex
  unset CARGO_TARGET_DIR
  mkdir -p build/debug
  cp "$root/target/artifacts/order.elf" build/debug/dex-lock
  cp build/release/sudt build/debug/
  CAPSULE_TEST_ENV=debug cargo +1.97.1 test --locked -p tests --lib _success | tee "$root/target/upstream-success.log"
  grep -Fq 'test result: ok. 3 passed;' "$root/target/upstream-success.log"
)

cargo test --locked --manifest-path node/Cargo.toml
