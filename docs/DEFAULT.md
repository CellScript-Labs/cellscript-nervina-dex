# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d) uses Edition 2027, authoring v17.
40 paired numeric exits match, including 25 rejections. The original-layout Lock runs the 29 reference pairs and 11 additional ordering cases. The separate typed order design maps 25 business cases. Two mixed-order trials exercise joint fills and cancellations. Each signed run compares the Rust sUDT, its CellScript translation and the SDK sample. The separate sample UDT fixtures cover 14 exact outcomes.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [orders](orders.json) | upstream | 29 | 12 | 908,900 | 8,859 | 12,816 | 12,877 | 1,472 | 557,056 |
| [orders](orders.json) | cellscript | 29 | 12 | 796,657 | 8,859 | 6,448 | 6,509 | 2,800 | 16,384 |
| [rejection-order](rejection-order.json) | upstream | 11 | 3 | 322,888 | 3,336 | 12,816 | 12,877 | 1,472 | 557,056 |
| [rejection-order](rejection-order.json) | cellscript | 11 | 3 | 270,088 | 3,336 | 6,448 | 6,509 | 2,800 | 16,384 |
| [native-orders](native-orders.json) | upstream | 25 | 11 | 828,399 | 7,717 | 12,816 | 12,877 | 1,472 | 557,056 |
| [native-orders](native-orders.json) | interoperable | 25 | 11 | 751,667 | 7,717 | 6,448 | 6,509 | 2,800 | 16,384 |
| [native-orders](native-orders.json) | native | 25 | 11 | 175,743 | 7,717 | 5,576 | 5,637 | 3,152 | 16,384 |
| [sudt](sudt.json) | upstream | 14 | 5 | 255,504 | 6,995 | 26,752 | 26,813 | 1,248 | 573,440 |
| [sudt](sudt.json) | cellscript | 14 | 5 | 103,333 | 6,995 | 4,864 | 4,925 | 2,336 | 16,384 |

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Follow the [project reproduction steps](../README.md#reproduce) to build the pinned executables. The [saved native](native-signed.json), [mixed](mixed-signed.json) and [token](tokens.json) transactions bind to the current programs. Earlier SDK experiments retain their own pins.

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/8ae681b2020bd88a81db93f938a6be355a328446)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
