#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
current=$root/research/current
mkdir -p target
work=$(mktemp -d "$root/target/repin.XXXXXXXX")
echo "Isolated replay in $work"
compiler=${CELLSCRIPT_REPO:-"$work/compiler.git"}
if [[ -z ${CELLSCRIPT_REPO:-} ]]; then
  git init -q --bare "$compiler"
  git -C "$compiler" fetch --no-tags --depth=1 https://github.com/CellScript-Labs/CellScript.git "$(cat "$current/compiler.rev")"
fi
compiler=$(realpath "$compiler")
baseline=$(cat "$current/translation.rev")
git cat-file -e "$baseline^{commit}" || { echo 'Use a full Git clone.' >&2; exit 1; }
mkdir "$work/project"
git archive "$baseline" | tar -xf - -C "$work/project"
cd "$work/project"
ln -s "$root/.deps" .deps
mkdir -p "$root/.deps"
lab=research/mixed-bundle
unset CARGO_TARGET_DIR
if [[ -z ${CKB_SDK_REPO:-} ]]; then
  git init -q --bare "$work/sdk.git"
  git -C "$work/sdk.git" fetch --no-tags --depth=1 https://github.com/nervosnetwork/ckb-sdk-rust.git "$(cat "$lab/sdk.rev")"
  CKB_SDK_REPO="$work/sdk.git"
fi
mkdir -p target/artifacts
./scripts/prepare.sh --node
./scripts/reference.sh
host=$PWD/target/current-host
export SDK_CLI="$host/debug/examples/cellc"
cp "$current/compiler.rev" "$lab/"
"$lab/prepare.sh" "$compiler" "$CKB_SDK_REPO"
for file in mixed-signed mixed-alternate mixed-ledger mixed-alternate-ledger tokens tokens-repeat token-ledger token-ledger-repeat; do
  cp "$current/$file.json" docs/
done
CARGO_TARGET_DIR="$host" cargo build --locked --manifest-path "$lab/Cargo.toml" --bins --examples
"$host/debug/dex-mixed-bundle"
cmp "$current/evidence.json" target/mixed-review/evidence.json
node "$lab/check.mjs"
cp target/mixed-review/order.elf target/artifacts/native.elf
for test in mixed::signed_orders tokens::both_currencies; do
  cargo test --locked --manifest-path node/Cargo.toml "receipts::$test" -- --exact |tee target/receipts.log
  grep -Fq 'test result: ok. 1 passed;' target/receipts.log
done
for test in mixed::spends_and_both_rejection_orders tokens::both_currency_ledgers; do
  cargo test --locked --test replay "native_ledger::$test" -- --exact |tee target/vm.log
  grep -Fq 'test result: ok. 1 passed;' target/vm.log
done
node "$current/compare.mjs" target/mixed-review
