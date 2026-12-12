# Order Lock compiler comparison

On 2026-12-12 the same [translation and test harness](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/749ec034de136d75aa6e2eddb1cca2edf24408ca) used two compiler commits. Both identify as 0.33.0-alpha.2. The second was available only in a local checkout at review time. Public CI continues to enforce the public reference. No source change to the order, compiler or upstream protocol was involved.

| Selected Lock group | [Public 1f465296](orders.json) | [Review 3ebcd53b](orders-3ebcd53b.json) |
| --- | ---: | ---: |
| Accepts / rejects | 12 / 17 | 12 / 17 |
| Accept cycles, sum | 437776 | 438057 |
| Reject cycles, sum | 415502 | 415753 |
| ELF bytes | 6464 | 6480 |
| Code cell CKB at the fixture layout | 6525 | 6541 |
| Peak stack bytes | 5008 | 4992 |
| Peak touched bytes | 20480 | 20480 |
| Runtime ProofPlan entries | 23 | 30 |

All 29 upstream observations, fixture payloads, translated exit codes and transaction lengths agree. The translated ELF hash changes, which also changes the deployed Lock identity. Group cost increases by 1 to 30 cycles on 28 cases and falls by 5 on `owner after order`. The 532 extra cycles across the corpus are a 0.062% increase. The measurements do not isolate a cause. Counting ProofPlan entries does not establish stronger verification. See [measurement scope](ORDER_LOCK.md) and [the distinct mixed settlement](https://github.com/CellScript-Labs/cellscript-ickb/blob/96bbaa4d63e63c2095839198bf54dd6dfc71f133/docs/ASSURANCE.md).

## Independent replay

Start with a fresh checkout of the cited translation commit. Set `COMPILER_REPO` to an independent Git checkout containing the review commit. Use the [reference prerequisites](ORDER_LOCK.md). The first run warms the host Cargo cache. Use an empty target directory for generated observations or move the initial observation aside.

```bash
set -eu
./scripts/reference.sh
cargo run --locked
cargo test --locked --test replay original_and_translated_order_lock
cmp docs/orders.json target/orders.json
mv target/orders.json target/orders-public.json
mv .deps/cellscript .deps/public
mkdir .deps/cellscript
git -C "$COMPILER_REPO" archive 3ebcd53b3ccdc004ea1a9878631c065d0890edfc | tar -x -C .deps/cellscript
cargo run --offline
echo '339ad4475f888a242c31f386acf0ce3801733f1e5e3710aa420590e03790c5b2  Cargo.lock' | sha256sum -c -
cargo test --locked --test replay original_and_translated_order_lock
```

The review lockfile adds `base64 0.22.1` to the checker dependencies. Rust 1.97.1 reports a **failed** final snapshot assertion at `tests/support/orders.rs:170` on the last command. A different failure requires separate investigation. The test writes `target/orders.json` immediately before this assertion. Compare it byte for byte with the linked review file from this report. The reference dex-lock SHA-256 is `89bb46fd6d163493852dff0cf1dcda670bcc032bd8bc93d3052fe0bdc6665692`. Keep the public snapshot and compiler pin intact in the maintained checkout.
