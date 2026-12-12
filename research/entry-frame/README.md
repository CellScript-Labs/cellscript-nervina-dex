# Removing the unused entry witness buffer

The [native Lock](../../src/native.cell) takes all four fields from Script arguments. Its 81-byte encoding stays fixed. The candidate compiler drops a 4,096-byte reservation for an unused witness payload. Both runs retain exact argument checks and the 1,024-byte Script load limit.

| Metric | [Control](control/native-orders.json) | [Candidate](candidate/native-orders.json) |
| --- | ---: | ---: |
| CKB-VM group cycles, 25 mapped requests summed | 235,916 | 229,104 |
| ELF bytes | 6,640 | 6,104 |
| Minimum code capacity, CKB | 6,701 | 6,165 |
| Maximum observed stack bytes | 8,624 | 4,528 |
| Maximum touched guest page bytes | 24,576 | 20,480 |
| Signed fill, order cycles | 12,002 | 11,728 |
| Signed cancellation, order cycles | 9,370 | 9,096 |

Each mapped request saves 4,096 stack bytes. Three cases reach 4,464 bytes in the candidate and the other 22 reach 4,528. Aggregate cycles drop 2.89%. The two compiler runs agree on all eleven accepts, fourteen business rejections and six separate native-format rejections, including all numeric exits. The four upstream-only parser cases remain outside this denominator. The upstream and original-layout CellScript rows are unchanged between these two compiler builds. The [older ABI comparison](../../docs/NATIVE_ORDERS.md) uses a different compiler and remains separate.

The [control receipts](control/native-signed.json) and [candidate receipts](candidate/native-signed.json) each cover the Rust Lock, the compatible CellScript Lock and the native Lock. Each profile posts, fills and cancels orders and rejects one short payment and two missing signatures. The [control](control/native-ledger.json) and [candidate](candidate/native-ledger.json) ledgers account for wallet and order groups separately. The compatible Lock remains at 48,913 cycles for a fill and 30,211 for cancellation. Fresh wallet work varies enough to reverse whole-transaction comparisons.

Both native builds emit 23 ProofPlan records with zero strict issues. The independent checker accepts the artifacts without claiming semantic equivalence. The generated SDK test verifies that the order requires no entry witness. The maker and buyer still sign their wallet inputs.

## Reproduce

The ordinary build continues to use [its public compiler](../../compiler.rev). CI also runs [the record comparison](compare.mjs). It checks saved values and relationships. A full replay requires a Git checkout containing both development commits. They may be unavailable from the public compiler remote.

Use the [project prerequisites](../../README.md#reproduce), Node 22.18 or later and a full clone of this repository. The script extracts [the study revision](baseline.rev) and each compiler revision under `target/entry-frame`, applies the same small [lockfile patch](deps.patch) for the checker's base64 dependency, and runs the unchanged project tests against the matching saved records. No public reference is overwritten. The [control](control.rev) is the immediate parent of the [candidate](candidate.rev). Both select the same upstream revision, host dependencies, toolchain and compiler defaults.

```bash
./scripts/reference.sh
node research/entry-frame/compare.mjs
research/entry-frame/replay.sh /path/to/CellScript
CKB_BIN=/path/to/ckb research/entry-frame/replay.sh /path/to/CellScript --live
```

The last command also creates two isolated CKB 0.207.0 nodes using [the project pin](../../node/ckb.rev). Fresh keys, hashes and wallet cycles can change. The saved comparison checks group costs separately. Use a distinct Cargo target directory for each compiler tree. Reusing build outputs across same-version path dependencies can select the wrong compiler. Verify the same program SHA-256 in the measured group, deployed code and signed replay.

These fixtures are finite execution evidence. Stack is the observed guest high-water mark. Touched guest pages are a separate measure. Code capacity assumes the test Lock with 61 bytes of overhead. New ELF bytes require a new deployment identity. Existing Cells continue to execute their own referenced programs.
