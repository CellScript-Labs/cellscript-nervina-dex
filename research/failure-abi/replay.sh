#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/failure-abi"
compiler=$(realpath "${1:?supply a local CellScript compiler checkout}")
test -f "$compiler/crates/cellscript-artifact-checker/Cargo.toml"
base=$(cat "$lab/baseline.rev")
git cat-file -e "$base^{commit}"
if [[ ! -f target/dex-lock ]]; then
    ./scripts/reference.sh
fi
test "$(git -C .deps/nervina-dex rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C .deps/nervina-dex status --porcelain)"
printf 'Compiler %s, baseline %s\n' "$(git -C "$compiler" rev-parse HEAD)" "$base"
mkdir -p target
trial=$(mktemp -d "$root/target/failure-abi.XXXXXXXX")
printf 'Trial %s\n' "$trial"
git archive "$base" | tar -x -C "$trial"
cd "$trial"
git init --quiet
git apply --unidiff-zero --check "$lab/harness.patch"
git apply --unidiff-zero "$lab/harness.patch"
cp -R "$lab/source/." .
mkdir -p .deps target docs/failure-abi
ln -s "$compiler" .deps/cellscript
ln -s "$root/.deps/nervina-dex" .deps/nervina-dex
cp "$root/target/dex-lock" target/
cp "$lab"/candidate/*.json docs/failure-abi/
cargo run --locked
cargo test --locked --test replay -- --test-threads=1 --skip selected_predicate_in_ckb_vm
for report in orders rejection-order; do
    cmp "target/$report.json" "$lab/candidate/$report.json"
done
# Leave the upstream checkout and release binaries untouched.
upstream="$trial/target/upstream-tests"
mkdir -p "$upstream/build"
git -C .deps/nervina-dex archive HEAD | tar -x -C "$upstream"
cp -R .deps/nervina-dex/build/release "$upstream/build/release"
cp -R .deps/nervina-dex/build/release "$upstream/build/debug"
cp target/artifacts/order.elf "$upstream/build/debug/dex-lock"
cd "$upstream"
for mode in release debug; do
    CAPSULE_TEST_ENV=$mode cargo +1.97.1 test --locked -p tests --lib -- --test-threads=1 | tee "$trial/target/$mode.log"
    grep -Fq 'test result: ok. 13 passed; 0 failed;' "$trial/target/$mode.log"
done
