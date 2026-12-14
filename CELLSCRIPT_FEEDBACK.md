# CellScript feedback · Nervina DEX

## Default build at [246a0694](compiler.rev)

40 paired numeric exits match, including 25 rejections. See the [VM measurements and replay](docs/DEFAULT.md). The additional ordering fixtures cover competing errors. Keep the typed order design separate when comparing wire layouts and original exit numbers.

## Owner comparison cost on 0.40

The [two-prefix control](tests/support/orders.rs) used 14,692 and 14,708
group cycles with the default image. The [v17 native image](research/checked-v17/entries.json)
reproduced by [a9a4ae8f](https://github.com/CellScript-Labs/CellScript/commit/a9a4ae8f20b75fb82683792925f8b8f90c277bdb)
used 9,218 and 9,234. Each prefix keeps its own original ceiling. The
absolute difference between them must stay within 16 cycles. Both
transactions must succeed and use the same program, stack, touched
memory and transaction length within each build. The default ledger
continues to check its exact historical measurements separately.

## Authoring v16 · Migration evidence

All 3 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## External program identity and execution · High · Test fixture corrected

Running the upstream sample currency at `87ad26c7` on CKB 0.207.0 failed during issuance with `InvalidInstruction` at `0x13fa6`. [The asset study](docs/TOKEN_ORDERS.md#asset-programs) records the original and separately rebuilt hashes. Use `./scripts/reference.sh` and compare the default build with `target/sudt`. The latter disables atomic instructions. This upstream build constraint leaves the original exchange program unchanged. Keep executable identity and actual Type execution in the acceptance record, even when upstream host tests pass.

## Path-dependent external artifact · High · Reproduced and corrected

The no-atomic Nervina sample kept source paths in its ELF. On the [first CI](https://github.com/CellScript-Labs/cellscript-nervina-dex/actions/runs/49018643585), deployed and rebuilt code hashes differed. Remapping the Cargo source prefix reproduced the runner hash locally. [The updated build](scripts/reference.sh) normalizes the prefix to `/cargo` and requires the new SHA-256 before replay. Two independent Cargo homes produced identical bytes. The [reissued deployments](docs/TOKEN_ORDERS.md#reproducing-the-signed-deployment) retain the full artifact checks. This is an upstream toolchain dependency, separate from the CellScript bundle path issue.

## Fresh-key cost variation · Low · Open

The [historical sample](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/27482e2da393f1a4e153cf0286fce3740d60b0e8/docs/TOKEN_ORDERS.md) used 26,327 and 26,312 cycles in the same Rust token Type across two fills. The exact path remains unresolved. Both current observations use 26,278 with the remapped program.

At compiler `1f465296` the native order uses 16,838 cycles in [Nervina A](docs/token-ledger.json) and 16,822 in [Nervina B](docs/token-ledger-repeat.json). Run `cargo test --locked --test replay orders::native_owner_comparison_cost -- --exact` after `./scripts/check.sh`. The synthetic control isolates a single additional equal byte before the first mismatch with the owner and reproduces a 16-cycle increase. Keep per-transaction cost gates and use matched inputs in compiler comparisons. No verdict changed.

## A successor Lock has no active input · Medium · Integration boundary

At `c4a998a86` run [the mixed bundle replay](research/mixed-bundle/). Both admission modes reproduce four spends exactly, including the empty order slots and 85-byte wallet witnesses. A cancellation that consumes only upstream and wallet inputs creates a native Lock on an output. Recipe correctly restricts executing Lock bindings to inputs. ProtocolBundle admission requires an artifact. Preserve an external construction path and distinguish a future deployment review from checked execution in the current transaction. Never add an artificial executing group to obtain an admission label.

## Failure order across independent Lock groups · Medium · Harness corrected

Run `./scripts/check.sh` with compiler `1f465296` and inspect [both swapped-payment controls](docs/MIXED_ORDERS.md#rejections-and-failure-order). The first proposal failed at input 1 with native code 5 while an early harness assumed input 0 and Rust code 6. Two saved runs now reproduce both first failures. For the pinned node, compute the first invalid group using full Script hashes before checking the reported source, data hash and code. Keep this separate from preserving guard order inside a single compiled program. No compiler change is required for node ordering.

## Generic identity fixture · Medium · Baseline refresh

During the [frame study](research/entry-frame/), the `c4a998a86` backend gate failed at `generic_identities::source_wire_symbol_interface_and_machine_identities_match_characterization`. The explicit `export_type_identity_characterization` test on `1f465296` reproduced the older file byte for byte. The control and `a624ca121` exported the same current file with twelve updated SHA-256 values across four cases. Syntax, instantiations and type facts matched. All four cases passed the checker and VM. Compiler commit `f0fdc0abf` refreshes those digests. Keep current-edition observations synchronized with emitted ELF and interface changes.

## Script-only entry decoding · Medium · Candidate measured

[The fixed-source study](research/entry-frame/) compares `c4a998a86` with its direct child `a624ca121`. The 81-byte native order needs no witness payload. Peak observed stack falls from 8,624 to 4,528 bytes, with 25 mapped verdicts and six native wire rejections unchanged. Existing compatible orders retain their original decoding path. Reproduce with `research/entry-frame/replay.sh /path/to/CellScript`. Retain the mixed decoder and its backing storage when an entry also has witness fields. The public compiler pin remains unchanged.

## CLI dependency warning · Low · Open

With the node dependency graph, `cargo build --locked --manifest-path node/Cargo.toml` reports deprecated `GenericArray::as_slice` in the CLI digest comparison at `src/cli/commands.rs` on `1f465296` and `c4a998a86`. The build succeeds. Prefer a direct slice of the digest and keep the existing executable suffix check.

## Lock arguments and stack reservation · Medium · Cost regression

Run `./scripts/check.sh` with `1f465296`. [The typed Lock](src/native.cell) has 81 fixed argument bytes and zero payload witness bytes. In [the mapped corpus](docs/NATIVE_ORDERS.md) observed stack reaches 8,624 bytes versus 5,008 for the compatible Lock. ELF grows from 6,464 to 6,640 bytes despite fewer source lines. Preserve exact decoding and all malformed-input rejections while measuring whether a Lock with only script arguments can use a smaller frame. The measured 3,616-byte increase includes the implementation change.

## Script argument builder · Medium · Integration

Run `node scripts/native.mjs` after `./scripts/check.sh`. The generated TypeScript builder on `1f465296` correctly omits the four `lock_args` from the entry witness. The study still needs explicit Script.args encoding in the posting application. A generated fixed-width Script codec could reuse the declared types, byte order and bounds. Keep it separate from witness encoding. Require the 81-byte vector and six malformed native cases in any replacement.

## Evidence boundary · High · Open

Run `./scripts/check.sh` and examine the [29 paired cases](docs/orders.json) and [10 earlier predicate cases](docs/measurements.json). [Signed native settlement](docs/SIGNED_NODE.md) now passes. The [signed token experiment](docs/TOKEN_ORDERS.md) now runs two external validators. [Both admission modes](research/mixed-bundle/) reproduce the recorded native order spends. These tests cover fixed deployments and selected requests. General asset and marketplace guarantees remain open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Variable Lock arguments · Medium · SDK integration

At compiler 1f465296 run `./scripts/check.sh` and compare `src/order.cell` with `target/artifacts/order.elf.meta.json`. The Lock has zero typed arguments. Its variable-length nested owner Script, big-endian price and conditional hash are decoded through raw context reads. The generic ABI cannot infer these application fields from the zero-parameter entry. The fixture must encode the payload manually. A general checked view over variable-length Molecule fields with explicit byte order could let callers share the same schema. This is an authoring limitation in this implementation. No checker error is inferred.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Wide amount costs · Medium · Measured

With compiler 1f465296, compare the [amount decoding experiment](docs/ORDER_LOCK.md#amount-decoding-experiment) against its previous commit. In the exact wide payment test the byte loop used 53,150 cycles. The two u64 reads used 41,046. The original Rust program used 37,898. These are selected group costs, including decoding the other Lock arguments. The expectation is that a checked fixed-width value has an efficient idiomatic load. Document a bounds-checked u128 pattern and investigate coalescing provably contiguous reads when their errors and gas behavior permit it. No language change specific to trading is needed.

## Diagnostic compatibility · Medium · Confirmed

At 1f465296, run `./scripts/node.sh` or inspect the [paired receipts](docs/signed.json). An underpayment by one shannon reaches input 0 on both sides. The Rust application returns code 7 and the CellScript guard returns 5. Callers expecting the upstream numeric error need a mapping. Preserve the failing predicate and its source map in client diagnostics. The protocol accepts and rejects the same examples. No production error ABI is claimed.

## Native host warning · Low · Open

With the separate node lockfile, run `cargo test --locked --manifest-path node/Cargo.toml` on Rust 1.97.1 after preparation. Compiler 1f465296 emits a deprecated GenericArray::as_slice warning in src/cli/commands.rs at line 1402. Expect a warning-free downstream build. Review the digest comparison against the supported generic-array version.

## Compiler comparison · Low · Measured regression

On unchanged order source 749ec034 and upstream 87ad26c7, follow the [independent reproduction](docs/COMPILER_COMPARISON.md) to compare public 1f465296 with local 3ebcd53b. The desired outcome is stable or lower cost at equal coverage, with any additional checks explained. All 29 translated exit codes match the public ones. The later compiler adds 16 ELF bytes and 532 group cycles in total, while peak stack falls by 16 bytes. The separate iCKB settlement adds 21 DEX cycles. The public snapshot correctly rejects the later output. Compare the lowering and generated code for the smallest increasing case and the cancellation case before attributing these changes to any particular compiler pass. Keep the protocol revision and Rust binary fixed.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/orders.json) for the [order, payment and owner cancellation](src/order.cell). For example, `fungible one short` returns 7 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 29 verdicts agree, but 15 of 17 rejections have different numbers. The two payment failures in rows 2 and 5 return distinct Rust codes. Both reach the same translated error.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 2 | `fungible one short` | 7 | 5 |
| 4 | `principal missing` | 7 | 5 |
| 5 | `price plus principal overflows` | 10 | 5 |
| 7 | `NFT one short` | 8 | 5 |
| 8 | `wide NFT quote` | 8 | 5 |
| 10 | `token one short` | 12 | 5 |
| 12 | `wrong unit` | 11 | 5 |
| 13 | `no unit` | 11 | 5 |
| 15 | `receiver bit` | 9 | 5 |
| 16 | `reserved bit` | 9 | 5 |
| 18 | `owner encoding` | 4 | 5 |
| 19 | `recipient differs` | 6 | 5 |
| 25 | `bad setup before cancellation` | 9 | 5 |
| 27 | `payment at wrong index` | 6 | 5 |
| 28 | `no output at selected index` | 1 | 3 |

## Order Lock compiler comparison · Low · 2026-12-12

[Reproduction, measurements and replay files](docs/development-040/README.md) cover 29 paired cases. Expected stable verdicts and bounded resource costs on identical sources. Compared with `1f465296`, both local development builds `3ebcd53b` and `5ee88b677` preserved every exit but changed the program and its costs. The two development executables match each other byte for byte. The ELF grew by 16 bytes and 28 fixtures use more cycles. Profile the common entry path while preserving exact witness and lock checks. The public fixtures remain pinned. Their exact cost snapshots reject the development output.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 6 application transactions and 10 slots, including 0 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/cancelled/tx/witnesses/0` in [the signed receipt](docs/signed.json). Expect the builder to preserve the raw zero-byte slot. The cancellation depends on precise witness positions. A 16-byte empty table would replace an actual zero-byte slot.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 2 of 6 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 6 standard tables, 4 raw empty slots and 0 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 · Failure identities and propagation · High · Pilot verified, integration open

[Failure ABI #143](https://github.com/CellScript-Labs/CellScript/issues/143) tracks the common compiler work. Reproduce with [the archived trial](research/failure-abi/README.md) and `./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --candidate`. Compare `1f465296`, unannotated `72c1bc7fa` and mapped `9cd120e58`. The mapped Nervina DEX native Lock matched **29/29 verdicts and numeric exits** in the original paired corpus. All 17 rejections agreed, up from 2/17 on the historical translation.

The default guard collapsed insufficient payment into 5. An out-of-range output or overflowing principal-plus-quote expression could fail before the mapped guard. The new order source checks output cardinality and the maximum safe quote before evaluating those expressions. Underpayment now returns 7 and overflow returns 10. A missing output still rejects. The 11 added precedence probes cover eight rejections and three successes.

**Cost and scope · Medium · Open.** The extra 104 ELF bytes and 16 peak stack bytes include an output-count check and an explicit arithmetic precondition. The selected entry gains one context read for output cardinality. The new read accounts for the deliberate source change. It belongs to the existing context-read dimension. Mapping an outer require cannot change a trap that occurs while evaluating its condition. A future checked operation could reduce duplicated arithmetic or cardinality tests if it preserves first failure and the new context read. Keep legacy errors separate from internal runtime identities even where a byte coincides. Keep [#85](https://github.com/CellScript-Labs/CellScript/issues/85) at three derived dimensions. Preserve [#88](https://github.com/CellScript-Labs/CellScript/issues/88) and test skipped failing operands and first-failure order under [#115](https://github.com/CellScript-Labs/CellScript/issues/115). The broader language issues retain their separate review criteria.

**Reproduction · Medium.** Cargo reused a mapped runner for an older git archive in a shared target directory. The unannotated DEX program then failed the candidate catalogue assertion. Every trial now isolates its build output and verifies the captured rows. On the compiler side, the schema 80 control still shipped schema 79 interface fixtures. Re-exporting the current identities on both compilers produced identical snapshots. The existing EffectFacts in all five interface vectors were unchanged. The two compilers also agreed on all eight stale scenario observations. Commit `788968d6f` synchronized those records with no change to any outcome or limit.

## 0.40 deployment identity · high migration impact

Reproduce with [the signed replay](research/current/) at `b52e7e278`. The previous signed records bind a different executable. Keep their deployment identities and issue fresh signatures for the new deployment. The native input occurs at both index 1 and index 0. Both modes preserve empty Witness slots and reject changed commitments. The mixed-order VM runs preserve the first rejected input for each recorded transaction.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.
