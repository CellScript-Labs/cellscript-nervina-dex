# CellScript feedback · Nervina DEX

## Evidence boundary · High · Open

Run `./scripts/check.sh` and examine the [29 paired cases](docs/orders.json) and [10 earlier predicate cases](docs/measurements.json). A real token validator, both assurance modes and signed node replay remain open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Variable Lock arguments · Medium · SDK integration

At compiler 1f465296 run `./scripts/check.sh` and compare `src/order.cell` with `target/artifacts/order.elf.meta.json`. The Lock has zero typed arguments. Its variable-length nested owner Script, big-endian price and conditional hash are decoded through raw context reads. The generic ABI cannot infer these application fields from the zero-parameter entry. The fixture must encode the payload manually. A general checked view over variable-length Molecule fields with explicit byte order could let callers share the same schema. This is an authoring limitation in this implementation. No checker error is inferred.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

## Wide amount costs · Medium · Measured

With compiler 1f465296, compare the [amount decoding experiment](docs/ORDER_LOCK.md#amount-decoding-experiment) against its previous commit. In the exact wide payment test the byte loop used 53,150 cycles. The two u64 reads used 41,046. The original Rust program used 37,898. These are selected group costs, including decoding the other Lock arguments. The expectation is that a checked fixed-width value has an efficient idiomatic load. Document a bounds-checked u128 pattern and investigate coalescing provably contiguous reads when their errors and gas behavior permit it. No language change specific to trading is needed.
