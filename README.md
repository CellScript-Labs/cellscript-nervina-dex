# Nervina DEX in CellScript

The [native order Lock](src/native.cell) uses a payload enum for token quantities. The [sample UDT](src/sudt.cell) implements owner issuance, exact amounts and group conservation. [Fourteen paired cases](docs/sudt.json) cover the original errors and the precedence of encoding errors over a sum overflow within the same group.

Two disposable chains executed the same order workflows with three currency programs each, including the translated sUDT. The [first ledger](docs/token-ledger.json) and [second ledger](docs/token-ledger-repeat.json) report individual transactions and script groups. The interoperable Lock retains the upstream encoding. Native orders use a different wire format. See [current measurements](docs/DEFAULT.md).

## Earlier studies

[Signed replay on 0.40](research/checked-v17/) covers 3 entries and 88 proof records in each admission mode. Both modes passed 16 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 default build](docs/DEFAULT.md)** · 40 paired numeric exits match, including 25 rejections. [Signed SDK replay](research/mixed-bundle/)

**[0.40 signed deployment](research/current/)** — Two signed deployments exercise native orders with Rust orders. Two additional settlements use Nervina and standard sUDT scripts.

**[Existing token settlement](docs/TOKEN_ORDERS.md)** · Two real external sUDT programs, a shared buyer, two independent makers, one atomic fill and a signed spend of the proceeds.

**[Original and native orders in one transaction](docs/MIXED_ORDERS.md)** · A buyer settles two independent makers. A maker can also sign an atomic cancellation and repost, then the new order can be filled. Two deployments exercise both first-failure orders.

**[Native orders](docs/NATIVE_ORDERS.md)** use fixed terms and leave witnesses to the wallets. All 25 mapped business cases match the upstream verdict. [The interoperability policy](docs/NATIVE.md) keeps the original deployment and wire tests separate.

**[Script argument cost study](research/entry-frame/)** · The same native source uses 4,096 fewer stack bytes on each mapped request. Both signed order operations save 274 group cycles.

**Experimental research.** The order Lock agrees with the original Rust program on 29 paired CKB-VM verdicts. Signed CKB orders, settlement and cancellation have committed on a pinned local node. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [nervina-labs/ckb-dex-contract](https://github.com/nervina-labs/ckb-dex-contract) at [`87ad26c74958bbc95d458df9133cdc32bfcd386d`](https://github.com/nervina-labs/ckb-dex-contract/tree/87ad26c74958bbc95d458df9133cdc32bfcd386d) |
| Original authors | Nervina Labs, including dylan, Dylan Duan, cipher wang and zhangyaning · [Full upstream history](https://github.com/nervina-labs/ckb-dex-contract/commits/87ad26c74958bbc95d458df9133cdc32bfcd386d) |
| Upstream license | No repository-wide license found at this pin |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `ff66ab05`](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## 0.40 Failure ABI trial

The mapped original-layout Nervina DEX Lock matched **29/29 verdicts and numeric exits** in the original paired corpus. All 17 rejections agreed, up from 2/17 on the historical translation. See the [separate source, signed node trials, costs and replay instructions](research/failure-abi/README.md). The default build now uses these errors.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

A sale quotes a big-endian u128 amount in the Lock arguments. The experiment reads the real serialized input Lock, compares the embedded owner Script with the output Lock, distinguishes fungible principal return from an NFT sale and checks exact, short, excess and wide payments.

[Order Lock](src/order.cell) · [Paired replay](docs/ORDER_LOCK.md) · [Signed node replay](docs/SIGNED_NODE.md) · [Original entry](https://github.com/nervina-labs/ckb-dex-contract/blob/87ad26c74958bbc95d458df9133cdc32bfcd386d/contracts/dex-lock/src/entry.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

The Lock checks owner cancellation, payment position and optional token settlement. The paired fixtures isolate those rules. They do not establish token conservation, owner signature verification or a deployable exchange. The separate node replay uses real secp256k1 signature Locks. The earlier ten-case Type-group experiment remains separate.

## Reproduce

Use a full Git clone and Node 22.18 or newer with npm for the signed SDK replay.

On Linux x86-64, install Node.js 22.18 or later, Git, Bash, Rust via rustup, Clang and LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install nightly-2023-12-04 --profile minimal --target riscv64imac-unknown-none-elf
./research/mixed-bundle/replay.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The Lock replay compares `target/orders.json` with [paired rows](docs/orders.json). The Type replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
