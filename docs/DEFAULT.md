# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/246a0694582619ed54f2f2d2f53d1fc730713fe9) uses Edition 2027, authoring v16.
40 paired numeric exits match, including 25 rejections. The original-layout Lock runs the 29 reference pairs and 11 additional ordering cases. The separate typed order design maps 25 business cases. Two mixed-order trials exercise joint fills and cancellations. Two token settlements use existing sUDT programs. The upstream suite runs 13 tests with the translated original-layout program.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [orders](orders.json) | Rust | 29 | 12 | 908,900 | 8,859 | 12,816 | 12,877 | 1,472 | 557,056 |
| [orders](orders.json) | CellScript | 29 | 12 | 871,578 | 8,859 | 6,512 | 6,573 | 2,800 | 16,384 |
| [rejection-order](rejection-order.json) | Rust | 11 | 3 | 322,888 | 3,336 | 12,816 | 12,877 | 1,472 | 557,056 |
| [rejection-order](rejection-order.json) | CellScript | 11 | 3 | 301,126 | 3,336 | 6,512 | 6,573 | 2,800 | 16,384 |

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Start with a full Git clone, the [project toolchain](../README.md#reproduce)
and Node 22.18 or newer with npm. From the repository root, run

```sh
./research/mixed-bundle/replay.sh
```

This includes the paired VM suite and [offline node replay](signed.json).
The [signed review](../research/mixed-bundle/) checks transaction bytes
through the generated Developer and Architect builders. The two modes
share the same [compiler revision](../compiler.rev) and use the
[pinned SDK](../research/mixed-bundle/sdk.rev).

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/8ae681b2020bd88a81db93f938a6be355a328446)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
