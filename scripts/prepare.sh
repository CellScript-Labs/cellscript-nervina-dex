#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

checkout() {
  local path=$1 repository=$2 revision=$3
  if [[ ! -e "$path" ]]; then
    local temp
    temp=$(mktemp -d "$path.XXXXXXXX")
    git -C "$temp" init -q
    git -C "$temp" fetch -q --no-tags --depth 1 "$repository" "$revision"
    git -C "$temp" checkout -q --detach FETCH_HEAD
    mv -T "$temp" "$path"
  fi
  [[ "$(git -C "$path" rev-parse HEAD)" == "$revision" && -z "$(git -C "$path" status --porcelain)" ]] ||
    { echo "Unexpected revision or local changes in $path" >&2; exit 1; }
}
mkdir -p .deps
checkout .deps/cellscript https://github.com/CellScript-Labs/CellScript.git "$(cat compiler.rev)"
checkout .deps/nervina-dex https://github.com/nervina-labs/ckb-dex-contract.git "$(cat upstream.rev)"
checkout .deps/ckb-sdk-rust https://github.com/nervosnetwork/ckb-sdk-rust.git "$(cat research/mixed-bundle/sdk.rev)"
echo 'b1a962cb43d88e777d9df0aa4e67270ee758d9abdd18b1c56b106a5eed149af9  .deps/ckb-sdk-rust/src/test-data/simple_udt' | sha256sum -c -
if [[ ${1:-} == --node ]]; then
  checkout .deps/ckb https://github.com/nervosnetwork/ckb.git "$(cat node/ckb.rev)"
fi
