#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide the compiler Git checkout}")
sdk=$(realpath "${2:?provide a Git checkout of ckb-sdk-rust}")
[[ $# == 2 ]]
mkdir -p "$repo/target"
NATIVE_IMAGES=$(mktemp -d "$repo/target/quantity.XXXXXXXX")
export NATIVE_IMAGES
echo "Quantity evidence in $NATIVE_IMAGES"
work="$NATIVE_IMAGES/work"
mkdir -p "$work/.deps/"{cellscript,ckb-sdk-rust} "$work/target/artifacts"
trap 'rm -r -- "$work"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$work"
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -x -C "$work/.deps/cellscript"
git -C "$sdk" archive "$(cat "$lab/sdk.rev")" | tar -x -C "$work/.deps/ckb-sdk-rust"
CARGO_TARGET_DIR=$(realpath -m "${CARGO_TARGET_DIR:-$repo/target/quantity-host}")
export CARGO_TARGET_DIR
cd "$work"
git apply --whitespace=error-all "$lab/measure.patch"
cat "$lab/quantity.rs" >> tests/support/orders.rs
(cd .deps/cellscript && cargo build --locked -p cellscript --bin cellc)
cli="$CARGO_TARGET_DIR/debug/cellc"
cp src/native.cell "$NATIVE_IMAGES/original.cell"
(
    cd "$NATIVE_IMAGES"
    node "$lab/variants.mjs"
    sha256sum --check "$lab/variants.sha256"
    for name in original flat tagged; do
        mkdir "$name"
        cp "$name.cell" "$name/native.cell"
        for assurance in compiled independent; do
            elf="$name-$assurance.elf"
            "$cli" "$name/native.cell" --entry-lock unlock --target riscv64-elf \
                --target-profile ckb --artifact-assurance "$assurance" -o "$elf"
            "$cli" verify-artifact "$elf" --expect-target-profile ckb --deny-fail-closed \
                --verify-sources --artifact-assurance "$assurance"
        done
        cmp "$name-compiled.elf" "$name-independent.elf"
    done
)
for mode in compiled independent; do
    for name in original flat tagged; do
        cp "$NATIVE_IMAGES/$name-$mode.elf" "$NATIVE_IMAGES/$name.elf"
    done
    cargo test --locked --test replay orders::quote_storage -- --exact --nocapture | tee "$NATIVE_IMAGES/$mode.log"
    grep -Fq 'test result: ok. 1 passed' "$NATIVE_IMAGES/$mode.log"
    mv "$NATIVE_IMAGES/observed.json" "$NATIVE_IMAGES/$mode.json"
done
cd "$NATIVE_IMAGES"
cmp compiled.json independent.json
node "$lab/compare.mjs"
