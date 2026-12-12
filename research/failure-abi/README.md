# 0.40 Failure ABI trial · Nervina DEX native Lock

The mapped Nervina DEX native Lock matched **29/29 verdicts and numeric exits** in the original paired corpus. All 17 rejections agreed, up from 2/17 on the historical translation. The complete upstream test library passed 13/13 with the original binary and 13/13 with the translated Lock. The extra 11 controls are outside the original 29 pairs. Removing defects in turn exposed exits 4, 9, 6, 10, 7 and finally 0. These checks cover malformed owner data, setup, recipient, arithmetic, payment and success. The remaining controls cover token type and amount, and cancellation precedence.

This study contributes to [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143). The [source](source/) is a second, opt-in translation against the same upstream revision. It preserves the historical implementation at [the baseline](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/8d6a9491635809296aca925b94d1bce6036a50de). New work is [MIT](../../LICENSE). See the [upstream attribution and scope](../../NOTICE.md). The trials establish behavior on selected inputs only. Production equivalence remains unproven.

## What changed

The default guard collapsed insufficient payment into 5. An out-of-range output or overflowing principal-plus-quote expression could fail before the mapped guard. The new order source checks output cardinality and the maximum safe quote before evaluating those expressions. Underpayment now returns 7 and overflow returns 10. A missing output still rejects. The 11 added precedence probes cover eight rejections and three successes.

The ABI assigns signed nonzero exit bytes to module-local error names. An ordinary assertion, a failed predicate evaluation and a rejected external verifier remain distinct in compiler evidence. Runtime and business errors can share a byte, so a number alone cannot identify every cause. The first reached failure takes precedence. No new programmer-written effect declaration is involved.

## Three comparisons

1. The historical translation uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The project, upstream, VM and dependency pins are recorded in the [report](report.json), [manifest](../../Cargo.toml) and [dependency lock](../../Cargo.lock).
2. The unannotated source on `72c1bc7fa3f55c1218201bde1395682c7289fad6` produced the [control](control/) data. This compiler has the same Git tree as `5ee88b677`. Replaying the same source on `9cd120e5875083fdd4e9daf3d6c2de7211df37bd` reproduced the control rows byte for byte.
3. The [mapped results](candidate/) use the latter compiler and the edited source. They include the cost of protocol-specific preconditions. The numeric budgets and their timing are recorded [separately](BUDGETS.md).

| Corpus | Source | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| orders | control | 12 | 17 | 438057 | 415753 | 6480 | 4992 | 20480 |
| orders | mapped | 12 | 17 | 446975 | 425511 | 6584 | 5008 | 20480 |
| rejection-order | control | 3 | 8 | 104835 | 190756 | 6480 | 4992 | 20480 |
| rejection-order | mapped | 3 | 8 | 106483 | 194975 | 6584 | 5008 | 20480 |

Cycle columns sum the observed group executions by outcome. Stack and touched bytes are maxima for the selected program. Touched pages are a memory proxy. They do not measure host RSS. Code-cell capacity, source and ELF digests, and original Rust costs are in the raw results and report. Each program uses its own deployment identity. Identical fixtures can require different script hashes, messages and signatures.

The extra 104 ELF bytes and 16 peak stack bytes include an output-count check and an explicit arithmetic precondition. The selected entry gains one context read for output cardinality. The new read accounts for the deliberate source change. It belongs to the existing context-read dimension. The strict no-increase target for the mapped program was missed. The separate same-source comparison passed.

| Entry | Source lines | Assigned identities | Failure proofs | Total proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| order | 93 → 110 | 10 | 20 | 35 → 57 | Added output cardinality |

Lines include comments and blanks. Assignment counts cover the selected executable. The harness compares the emitted catalogue, effect sets and proof counts to the report and requires zero strict issues. It calls the independent artifact checker on ELF, metadata, lowering record and source map. These checks validate the emitted contract within the admitted scope. They cannot derive the upstream program's intended error ordering.

## Signed execution

[Fresh receipts](signed.json) were collected on a disposable CKB 0.207.0 chain at [the project pin](../../node/ckb.rev). Both programs deployed and completed posting, a full fill and cancellation. Underpayment returned 7 in both. Missing buyer and owner signatures each returned -2 at the outer Lock. These two signature controls remain outside the order error count. The [node patch](node.patch) removes historical exceptions for different error codes. The tests keep independent program identities and check the original numeric expectations. These controls stay outside the paired totals. Historical receipts remain untouched. No mainnet deployment was performed.

## Reproduce

Use a full Git clone containing the commit in [baseline.rev](baseline.rev) and the [project prerequisites](../../README.md#reproduce). The compiler in [compiler.rev](compiler.rev) was a local development commit at measurement time. A checkout containing that commit is required for live recompilation. The historical build and archived evidence tests run without that candidate. The scripts use isolated Cargo target directories to avoid reusing binaries from archived sources with older timestamps.

```bash
./scripts/prepare.sh
cargo test --locked --test failure_abi_evidence
./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --control
./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --candidate
```

The first replay compiles unannotated sources. The second uses the mapped source, runs the selected upstream tests and verifies the archived public node receipts. Both rebuild the original paired VM suites and compare full JSON output. The unrelated standalone predicate test runs in the ordinary project suite. The scripts use the pinned original programs from `./scripts/reference.sh`, building them when absent. Use `--control` with the control checkout for the earlier measurement. The default project CI checks the archived evidence, independently of access to the development compiler.

For fresh signed execution, set `CKB_BIN` to a trusted local executable built at the project pin. Set `TRIAL` to the directory printed by the candidate replay. The node client uses its original locked tooling dependencies.

```bash
./research/failure-abi/signed.sh "$TRIAL" --live
```

Fresh signatures and block hashes can differ. Compare committed status, deployment bindings, rejected groups, numeric codes and signature validity. Preserve the [witness policy](../../docs/WITNESS.md) when extending these controls.

## Limits

Mapping an outer require cannot change a trap that occurs while evaluating its condition. A future checked operation could reduce duplicated arithmetic or cardinality tests if it preserves first failure and the new context read. Keep legacy errors separate from internal runtime identities even where a byte coincides. See the [feedback register](../../CELLSCRIPT_FEEDBACK.md) for the open compatibility and performance work.
