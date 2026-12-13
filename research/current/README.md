# Signed deployment on CellScript 0.40

Two signed deployments exercise native orders with Rust orders. Two additional settlements use Nervina and standard sUDT scripts.

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) produced a 6104-byte executable with 23 ProofPlan records. Its [signed projections](evidence.json) bind the new script and transaction identities. [The control](../mixed-bundle/) retains the earlier deployment. A new data hash requires its own deployment review. This experiment leaves existing Cells and production authorizations unchanged.

| Projection | Packed bytes |
| --- | ---: |
| first-filled | 747 |
| first-settled | 549 |
| alternate-filled | 747 |
| alternate-settled | 549 |
| nervina-filled | 1087 |
| standard-filled | 1087 |

The native input occurs at both index 1 and index 0. Both modes preserve empty Witness slots and reject changed commitments. The mixed-order VM runs preserve the first rejected input for each recorded transaction.

## Reproduce

Use a full clone with the [normal prerequisites](../../README.md), Node 22.18 or later and the pinned Rust toolchains. Run `./research/current/replay.sh`. It extracts [the original translation](translation.rev) under `target` and checks the new receipts with both SDKs and the VM. The final [comparison](compare.mjs) checks the executable digest, proof count, signed identities and per-step properties against the prior run. Set `CELLSCRIPT_REPO` and `CKB_SDK_REPO` to local Git checkouts to reuse pinned objects. The study covers the listed fixtures only.
