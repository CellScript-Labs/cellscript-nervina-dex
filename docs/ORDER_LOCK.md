# Nervina DEX order Lock

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/8ae681b2020bd88a81db93f938a6be355a328446/docs/ORDER_LOCK.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

## Replay at 87ad26c7

Run `./scripts/check.sh`. The [reference builder](../scripts/reference.sh) uses the upstream Rust toolchain nightly-2023-12-04 for the two release binaries with the original Cargo.lock, RISC-V IMAC target, Clang and llvm-ar. Target flags suppress the host compiler's unsupported warning options and unused driver arguments in ckb-std. No upstream file is patched. Rust 1.97.1 runs the host tests. The upstream [argument parser](https://github.com/nervina-labs/ckb-dex-contract/blob/87ad26c74958bbc95d458df9133cdc32bfcd386d/contracts/dex-lock/src/helper.rs) and [entry](https://github.com/nervina-labs/ckb-dex-contract/blob/87ad26c74958bbc95d458df9133cdc32bfcd386d/contracts/dex-lock/src/entry.rs) define the reference.

All 13 upstream tests passed with their own release programs. The upstream suite's three successful transactions also passed with only dex-lock replaced by the independently checked [CellScript Lock](../src/order.cell). The original sudt remains unchanged. The debug folder selects the alternate binary through the upstream Loader. Error tests there require Rust-specific codes, so the three successes are a separate, filtered run. The paired experiment checks rejection verdicts independently.

## Wire contract

The Lock reads the first group input's serialized Script. Its argument bytes start at offset 53. A Molecule Script for the owner comes first. The implementation checks its lengths, field offsets and nested Bytes prefix. Next come a one-byte setup, a big-endian u128 quote and, for token settlement, a 32-byte Type hash. The supported setup values are 0, 2, 4 and 6. The receiver bit remains unsupported. Unused trailing bytes remain tolerated. No witness is needed by this specific Lock.

After parsing, any input with the embedded owner Lock can cancel. Otherwise the output at the first matching order input must pay that owner. The translation uses the group hash to select that input, assuming collision resistance, while the reference compares complete Script bytes. Owner comparisons use serialized bytes on both paths. A CKB sale of fungible assets returns principal plus price. The translated check uses guarded subtraction to avoid u128 overflow. NFT sales require just the quote. Token settlement requires the exact Type hash and a 16-byte little-endian u128 amount. The upstream implementation relies on the external token script for the data length. The translation explicitly checks it. Malformed token data and trap equivalence remain outside this corpus.

## Measurements

The paired [fixtures](../tests/support/orders.rs) use the local Rust lockfile, ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. For each case the two transactions have matching structure and size, with their own code identities. The harness checks the Rust exit, acceptance on both sides, whole-transaction script verdict, scheduler and trace agreement, selected Lock ELF hash and every [recorded value](orders.json). The ceiling is 100 million cycles per run. Each of 12 accepts and 17 rejections contributes once per implementation.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 12816 | 12877 | 416430 | 492470 | 1472 | 557056 |
| CellScript | 6464 | 6525 | 437776 | 415502 | 5008 | 20480 |

The translated Lock used more cycles on 8 cases including all three successful or underpaid token transfers. On the exact wide token payment the cost rose from 37,898 to 41,046 cycles. The Lock has 86 nonblank, non-comment lines, 23 ProofPlan records and zero strict findings. See the [measurement definitions](EQUIVALENCE.md) for the code Cell, stack and guest page assumptions. These are finite observations. Exit numbers, ELF hashes, stack use and the programs' dependency identities differ.

The fixtures isolate the Lock. They deliberately use always-success owner and token scripts, and can omit real funding, signatures or balanced capacities. Their results do not establish token conservation, independent authorization, network acceptance, safe migration or production equivalence. The [handover checklist](HANDOVER.md) applies.

## Amount decoding experiment

The [previous run](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/5c2c51ced2c44756886beeb17addeb02e97fb14d/docs/orders.json) read sixteen individual bytes after checking the data length. The new version uses two little-endian u64 reads, widens both and reconstructs the same u128. All 29 fixture definitions and Rust observations were unchanged. The exact wide payment fell from 53,150 to 41,046 cycles, still above Rust. The translated ELF shrank by 40 bytes. Total accepted cycles fell from 462,066 to 437,776, still 5.1% above Rust. The peak observed stack and touched pages did not change. This is an implementation change on the same compiler.
