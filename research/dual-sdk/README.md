# Authoring v16 transactions under both SDK modes

Two separate deployments supply fill and settlement for a mixed
order. Two additional fills cover the Nervina and standard test
currencies. The six rows retain the native Lock and external wallet
positions, amounts and order terms. The second deployment uses
[these additional receipts](repeat/) and the same measured programs.

Developer mode compiles the frozen source. Architect mode consumes the
independent artifact, metadata, lowering record and source map. Each
materialization must match the corresponding packed transaction. The
[local checks](binding.mjs) require the exact ELF digest, ProofPlan and
EffectFacts from [the entry manifest](../authoring-v16/entries.json)
in both modes. The generated TypeScript builders check the selected
witness contract. [The records](evidence.json) preserve the distinction
between the two assurance levels.

## Reproduce

Use Node 22.18 or newer. Prepare the pinned dependencies and reference
programs as in [the signed study](../authoring-v16/signed/). Set
`CELLC` to the absolute path of a binary built at [compiler.rev](compiler.rev).
The two arguments below are Git clones containing that revision and
[the SDK revision](../mixed-bundle/sdk.rev).

```sh
research/dual-sdk/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The driver extracts [source.rev](source.rev), verifies the signed
receipt checksums and stages both deployments for the earlier
harness in a temporary tree. It runs the locked Rust
driver and generated SDK checks and compares the full output.


The selected deployment bytes match the [signed study](../authoring-v16/signed/).
These checks reuse the actual signatures. External scripts and message
construction retain their original verification boundaries. The results
do not establish whole-protocol equivalence.
