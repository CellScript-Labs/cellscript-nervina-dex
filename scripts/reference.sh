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

# Keep the default upstream DEX and its original fixtures. Build its sample
# currency from the same source without atomic instructions for signed issuance.
# The no-A build embeds dependency source locations in panic strings.
# Keep these paths stable across users without changing the upstream test build.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
flags=$(printf '%s\037%s\037%s' '-C' 'target-feature=-a' "--remap-path-prefix=${cargo_home%/}=/cargo")
CARGO_TARGET_DIR="$root/target/sudt-imc" CARGO_ENCODED_RUSTFLAGS="$flags" \
  CFLAGS_riscv64imac_unknown_none_elf="${CFLAGS_riscv64imac_unknown_none_elf/rv64imac/rv64imc}" \
  cargo +nightly-2023-12-04 build --locked --release --target "$target" -p sudt
cp "$root/target/sudt-imc/$target/release/sudt" "$root/target/sudt"
printf '%s  %s\n' '76ce43ec72d763172b1e482495bcd9ec68199b27895a67ef79d22ab0c38a2a83' "$root/target/sudt" | sha256sum -c -
