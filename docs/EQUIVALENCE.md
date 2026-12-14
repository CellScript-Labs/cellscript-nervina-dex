# Nervina DEX evidence · 2026-12-12

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/8ae681b2020bd88a81db93f938a6be355a328446/docs/EQUIVALENCE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

## Reference and coverage

[Upstream revision](https://github.com/nervina-labs/ckb-dex-contract/tree/87ad26c74958bbc95d458df9133cdc32bfcd386d) · [Entry source](https://github.com/nervina-labs/ckb-dex-contract/blob/87ad26c74958bbc95d458df9133cdc32bfcd386d/contracts/dex-lock/src/entry.rs) · [Entry history](https://github.com/nervina-labs/ckb-dex-contract/commits/87ad26c74958bbc95d458df9133cdc32bfcd386d/contracts/dex-lock/src/entry.rs)

The order checker gained the optional unit type hash in c7e2ad5. Running an older native-only fixture set would miss this branch.

A sale quotes a big-endian u128 amount in the Lock arguments. The experiment reads the real serialized input Lock, compares the embedded owner Script with the output Lock, distinguishes fungible principal return from an NFT sale and checks exact, short, excess and wide payments.

Rust dex-lock and sudt are separate binaries. The currency branch also relies on an external token Type script. No original code is vendored.

## Native Lock

See the [29-case order Lock comparison](ORDER_LOCK.md) for paired Rust and CellScript costs and replay of the three successful orders from the upstream suite.

## Earlier Type-group experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 10 cases with 3 expected accepts and 7 expected rejections. The test checks all rows against the tracked results. The CellScript source has 24 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 3112 | 3173 | 56571 | 94522 | 2864 | 12288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Acceptance boundary

The earlier Type-group experiment assumes a 53-byte owner Script, no owner input and CKB settlement. Only the separate Lock experiment covers variable owner arguments, owner inputs, the first matching position, token payments and invalid setup.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. A [signed node run](SIGNED_NODE.md) covers CKB orders. Developer and Architect ProtocolBundle acceptance, production authorization, audit and mainnet identity remain open. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
