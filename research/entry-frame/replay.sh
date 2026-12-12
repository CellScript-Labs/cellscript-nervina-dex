#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab=$root/research/entry-frame
compiler=$(realpath "${1:?pass a local CellScript checkout containing both revisions}")
if [[ $# -gt 2 || (${2:-} != "" && ${2:-} != --live) ]]; then
  echo "Usage: $0 /path/to/CellScript [--live]" >&2
  exit 2
fi
node "$lab/compare.mjs"
if [[ ${2:-} == --live ]]; then
  ./scripts/prepare.sh --node
  export CKB_BIN=$(realpath "${CKB_BIN:?set CKB_BIN to the pinned node executable}")
fi
# Run scripts/reference.sh once before starting this comparison.
test "$(git -C .deps/nervina-dex rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C .deps/nervina-dex status --porcelain --untracked-files=no)"
mkdir -p target/entry-frame
run_case() {
  local log
  log=$(mktemp "$trial/target/result.XXXXXXXX")
  cargo test --locked "$@" | tee "$log"
  grep -Fq "test result: ok. 1 passed; 0 failed;" "$log"
}
for arm in control candidate; do
  (
    revision=$(cat "$lab/$arm.rev")
    trial=$(mktemp -d "$root/target/entry-frame/$arm.XXXXXXXX")
    echo "Replaying $revision in $trial"
    git archive "$(cat "$lab/baseline.rev")" | tar -x -C "$trial"
    cd "$trial"
    mkdir -p .deps/cellscript target
    git -C "$compiler" archive "$revision" | tar -x -C .deps/cellscript
    patch -s -p1 < "$lab/deps.patch"
    cp "$lab/$arm/"*.json docs/
    export CARGO_TARGET_DIR="$root/target/entry-frame/$arm"
    cp "$root/.deps/nervina-dex/build/release/dex-lock" target/
    cargo run --locked
    cargo run --locked --example cellc -- gen-builder --metadata target/artifacts/native.elf.meta.json --target typescript -o target/native-sdk
    node scripts/native.mjs
    run_case --test replay orders::native_terms -- --exact --test-threads=1
    run_case --test replay native_ledger::saved_native_orders -- --exact
    run_case --manifest-path node/Cargo.toml receipts::native_signatures -- --exact
    if [[ ${2:-} == --live ]]; then
      ln -s "$root/.deps/ckb" .deps/ckb
      export RUN_DIR="$trial/target/chain"
      mkdir "$RUN_DIR"
      cargo run --locked --manifest-path node/Cargo.toml
      run_case --manifest-path node/Cargo.toml receipts::fresh_native -- --ignored --exact
      run_case --test replay native_ledger::fresh -- --ignored --exact
    fi
  )
done
