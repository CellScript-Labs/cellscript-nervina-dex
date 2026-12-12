#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/check.sh
./scripts/prepare.sh --node
if [[ -z ${CKB_BIN:-} ]]; then
  (cd .deps/ckb && unset CARGO_TARGET_DIR && cargo +1.95.0 build --locked --bin ckb)
  CKB_BIN="$PWD/.deps/ckb/target/debug/ckb"
fi
export CKB_BIN
RUN_DIR=$(mktemp -d "$PWD/target/devnet.XXXXXXXX")
export RUN_DIR
printf 'Local evidence directory %s\n' "$RUN_DIR"
cargo run --locked --manifest-path node/Cargo.toml
cargo test --locked --manifest-path node/Cargo.toml receipts::fresh_native -- --ignored --exact | tee "$RUN_DIR/signers.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/signers.log"
cargo test --locked --test replay native_ledger::fresh -- --ignored --exact | tee "$RUN_DIR/verify.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/verify.log"

cargo test --locked --manifest-path node/Cargo.toml receipts::mixed::fresh -- --ignored --exact | tee "$RUN_DIR/mixed-signers.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/mixed-signers.log"
cargo test --locked --test replay native_ledger::mixed::fresh -- --ignored --exact | tee "$RUN_DIR/mixed-verify.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/mixed-verify.log"

cargo test --locked --manifest-path node/Cargo.toml receipts::tokens::fresh -- --ignored --exact | tee "$RUN_DIR/token-signers.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/token-signers.log"
cargo test --locked --test replay native_ledger::tokens::fresh -- --ignored --exact | tee "$RUN_DIR/token-verify.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/token-verify.log"
