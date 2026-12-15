# Inlined token amount checks on 0.40

This comparison uses the native Nervina order Lock at [ef500d8](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/ef500d8b59baa90728773136e9c721cbe5a7e5e5/src/native.cell) and [CellScript b6cbf49a](https://github.com/CellScript-Labs/CellScript/commit/b6cbf49a0b373e8ba456c7d795afbe568fd09426).
The [variants](variants.mjs) move the quote comparison into the caller and
return either a flag with a `u128` or a two-variant enum. Both maintain
the original Type, identity and length checks and high-word-first reads.
The original helper returns a boolean. The application sources stay unchanged.

| Form | Group cycles | Instructions | ECALLs | Peak stack bytes | Lock frame bytes | ELF bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original boolean | 225,110 | 36,114 | 215 | 3,152 | 1,808 | 5,584 |
| Flat record | 237,359 | 40,007 | 215 | 3,760 | 2,416 | 6,208 |
| Enum | 225,061 | 36,121 | 215 | 3,152 | 1,808 | 5,576 |

These are totals for 35 cases in one assurance mode. Both modes produced
the same ELF bytes and measurements for each form. The [per-case results](summary.json)
show no stack increase over the original and no cycle increase over the
record. Seven enum runs cost one more cycle each than the boolean.
The peak touched memory was 16,384 bytes throughout.

The [observer](quantity.rs) runs 25 business cases, six malformed native
encodings and four amount boundaries covering zero, bit 127 and maximum
`u128`. Four malformed legacy shapes have no native representation.
Each form accepts 14 cases and refuses 21. The fixture checks the whole
transaction verdict and the group exit. The [test overlay](measure.patch)
assigns the same code Type identity and input OutPoints to all three
variants in separate deterministic CKB test contexts. It records which
ELF actually executed. These fixtures measure fixed inputs, with no claim
about deployed identity or the original Rust implementation.

The [comparison](compare.mjs) checks numeric exits, transaction digests,
resolved input Cells, Script hashes and syscall counts by case. It
checks complete inlining in the independent lowering record and requires
the enum to use no more stack than either control and no more cycles than
the record on each path. The existing two owner-prefix checks run
separately for every form, including their original ceilings and maximum
difference of 16 cycles. Retained cross-package calls have a separate
[compiler fixture](https://github.com/CellScript-Labs/CellScript/blob/b6cbf49a0b373e8ba456c7d795afbe568fd09426/tests/zero_cost_abstractions/sum_results.rs).

## Reproduction

Use Node 22, the repository Rust toolchain and complete Git checkouts
containing [the compiler](compiler.rev), [CKB SDK](sdk.rev) and [application](source.rev) revisions.

```sh
./research/native-quantity-v17/replay.sh ../CellScript ../ckb-sdk-rust
```

The script prints the result directory before building. It keeps the
source variants, ELF files, sidecars, observations and summary there.
