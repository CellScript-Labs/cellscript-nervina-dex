# Issue candidate · Distinguish a failed condition from its numeric exit in migration tools

Unfiled SDK and diagnostics request. Medium severity for downstream clients that interpret numeric application errors. Measured on 2026-12-12 with [CellScript 1f465296](https://github.com/CellScript-Labs/CellScript/tree/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1 and Linux x86-64.

## Reproduce two different errors that share one exit

Run `./scripts/check.sh` at [the recorded DEX revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/def7e77cdd3fb33992aba7f0bcf0dafef1552289) and inspect the paired file.

```bash
jq -r '.[] | select(.fixture.name == "fungible one short" or .fixture.name == "price plus principal overflows") | [.fixture.name,.upstream.exit,.cellscript.exit] | @tsv' docs/orders.json
```

The Rust Lock returns 7 on underpayment and 10 on overflow. Both CellScript executions return 5. A client using only the new exit cannot distinguish them. Even a source span for the shared [payment check](../src/order.cell) may identify several reasons. The [local node receipts](SIGNED_NODE.md) independently demonstrate the underpayment difference. All four fixture executions reject.

The [generic lowering path](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/src/ir/checks.rs#L68-L102) records the checked condition and uses [AssertionFailed](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/src/runtime_errors.rs#L13) for ordinary failed requirements. Other guards can produce more specific codes. A delegated verifier can supply its own exit. Numeric differences across independently authored programs do not establish compiler miscompilation.

## Cross-project evidence

Each link fixes the source inventory used for this count. A row compares the observed exit of the selected Script group on the two sides. For JSON objects read `.pairs`. For arrays read the root. Report a different code when `.upstream.exit != .cellscript.exit`. No success or failure verdict changed within this set. This excludes historical iCKB scenario programs, one-sided controls, isolated framing tests, alternate compilers, node receipts and mixed settlements.

| Inputs | Pairs | Rejected | Different exit | Changed to 5 |
| --- | ---: | ---: | ---: | ---: |
| [iCKB](https://github.com/CellScript-Labs/cellscript-ickb/blob/96bbaa4d63e63c2095839198bf54dd6dfc71f133/docs/match.json) | 31 | 20 | 20 | 15 |
| [Spore](https://github.com/CellScript-Labs/cellscript-spore/blob/bb579736079c2674bbbaed17dd1cc537e72d8fee/docs/transfers.json) | 37 | 21 | 21 | 21 |
| [Nervina DEX](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/def7e77cdd3fb33992aba7f0bcf0dafef1552289/docs/orders.json) | 29 | 17 | 15 | 14 |
| [Transaction Co-Build](https://github.com/CellScript-Labs/cellscript-cobuild/blob/310ea37328b992c8495427c61a8f5baf11b6a95b/docs/messages.json) | 25 | 12 | 0 | 0 |
| [Fiber Scripts](https://github.com/CellScript-Labs/cellscript-fiber/blob/ba43f6e2a48da9381c355719f063b64e802d748c/docs/funding.json) | 12 | 7 | 4 | 4 |
| [Perun](https://github.com/CellScript-Labs/cellscript-perun/blob/d45787c781e7840bd72477f75edd09a300b78a4e/docs/measurements.json) | 9 | 6 | 6 | 3 |
| [RGB++](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/5b3cd8a638eb637f4da2600c82a08561ff1d69da/docs/time-lock.json) | 15 | 10 | 5 | 5 |
| [Bitcoin SPV Contracts](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/blob/4b4b7bbfaedf715eaac5cbc3d87dc519ba4e3824/docs/lifecycle.json) | 21 | 14 | 14 | 14 |
| [Quantum Resistant Lock Scripts](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/blob/7f67349399d1bf4a466375bcd900b4c0a8d40304/docs/policy.json) | 10 | 8 | 6 | 5 |
| [ML-DSA and Falcon Locks](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/blob/59ba8803283a1b44d3d29badd704f9384ffcb8c8/docs/policy.json) | 9 | 8 | 6 | 4 |
| Total | 198 | 123 | 97 | 85 |

The Type demo is a useful control with equal codes. Signed and delegated paths change the deployed identity and may change the digest. Counts measure these tests only. Neither equal exits nor different exits determine equivalence of two internal failure paths.

## Proposed behavior and acceptance

- Provide a documented way to associate a checked artifact, Script group, execution generation and failing instruction with a source condition where the trace supports that conclusion. Reuse the existing lowering and source maps.
- Keep the observed numeric exit intact. Distinguish an external verifier's code from the parent runtime code. Without enough trace data, report ambiguity and avoid guessing an original application error.
- Include a regression with multiple guards returning 5, one guard covering multiple payment failures, and an external verifier returning its own number. Check both trace-assisted and exit-only diagnostics.
- Keep application-specific descriptions outside the compiler. A diagnostics-only change should preserve transaction bytes, acceptance, ELF hash and cycles.
