# Settling and replacing an existing order

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/8ae681b2020bd88a81db93f938a6be355a328446/docs/MIXED_ORDERS.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

A buyer can fill an original Rust order and a native CellScript order atomically. The old maker can also cancel and repost a second order atomically. These are different operations with different authorization requirements. Both were exercised on two disposable CKB 0.207.0 chains with fresh keys using the [upstream revision](../upstream.rev), [public compiler](../compiler.rev) and [pinned node](../node/ckb.rev).

## One payment transaction

Alice first signs a posting of two original orders. Bob separately posts a [native order](NATIVE_ORDERS.md). The three people have distinct standard secp256k1 Locks. Each order binds 500 CKB principal and a 20 CKB quote, with setup 0 and no token Type. Alice's order still executes the unmodified upstream Lock. Bob's executes [the typed Lock](../src/native.cell).

| Index | Input | Output | Witness |
| ---: | --- | --- | --- |
| 0 | Alice's first original order | 520 CKB to Alice | Empty bytes |
| 1 | Bob's native order | 520 CKB to Bob | Empty bytes |
| 2 | Buyer's wallet | Buyer change, down 40 CKB | Standard wallet signature |

The buyer signs once. Each order independently checks the output at the position of its first matching input. Neither order needs a witness payload. The buyer can settle both without a new signature from either maker. The resolved inputs, placement and two code dependencies must be correct before signing. This example makes no claim about arbitrary repeated orders in a single Lock group.

## One replacement transaction

Alice spends her second old order and an input controlled by the exact maker Lock embedded in its arguments. The upstream program admits cancellation using that owner input. The standard Lock verifies the maker signature. Output 0 is a new native 500 CKB order. Output 1 returns the full 500 CKB wallet input to Alice. The buyer then spends the new order in a separate transaction and pays Alice 520 CKB.

**The old Lock permits cancellation without enforcing any successor.** The [application check](../node/src/mixed.rs) reads the old maker Script and big-endian quote, verifies the configured deployments, derives the full maker Script hash and little-endian native quote, then compares the complete unsigned proposal with the expected zero-fee transaction. Alice signs only after this check. The [signer tests](../node/src/receipts/mixed.rs) reject changes to the replacement fields, code identity, input, dependency, capacity, change Lock, data and witness. This check belongs at the maker's trusted signing boundary. Once the order exists, the native Lock checks its own terms. A third party cannot assume the authority to convert existing Cells.

## Measured execution

| Operation | Transaction bytes | Rust order cycles | Native order cycles | Total A | Total B |
| --- | ---: | ---: | ---: | ---: | ---: |
| Joint fill | 747 | 42,510 | 13,911 | 1,780,027 | 1,763,705 |
| Maker cancels and reposts | 610 | 24,279 | — | 1,741,472 | 1,730,273 |
| Buyer fills replacement | 549 | — | 12,002 | 1,722,738 | 1,693,418 |

The [first receipt](mixed-signed.json) and [second receipt](mixed-alternate.json) each contain a setup transaction, five signed application commits and seven rejected dry runs. Each ledger ([A](mixed-ledger.json), [B](mixed-alternate-ledger.json)) sums all executed groups including the wallet to the node total. The public native program uses 8,624 observed stack bytes on the fills. The [separate compiler experiment](../research/entry-frame/) uses different deployment identities.

## Rejections and failure order

| Proposal | First rejected group and exit |
| --- | --- |
| Short by one shannon on Alice's order | Input 0, Rust, 7 |
| Short by one shannon on Bob's order | Input 1, native, 5 |
| Exchange the two makers' payments | A reports input 0, Rust, 6. B reports input 1, native, 5 |
| Remove the buyer signature | Input 2, wallet, −2 |
| Taker tries to replace Alice's order with only the taker's wallet input | Input 0, Rust, 6 |
| Remove the maker signature from the valid replacement | Input 1, wallet, −2 |
| Short by one shannon on the replacement | Input 0, native, 5 |

All controls other than missing signatures are signed over their own transaction bytes. Swapping the two payment outputs invalidates both orders. The pinned node stores [Lock groups keyed by Script hash](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L657) and [checks the groups in iteration order](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/verify.rs#L201-L210). New makers change the hash order. The test predicts which failure comes first from the two actual Script hashes, then checks the input index, data hash and exit code. A compiler can preserve a guard order inside a group. The host controls the order between groups.

## Recipe and ProtocolBundle

The [two-mode replay](../research/mixed-bundle/) reconstructs both joint fills and both replacement fills byte for byte from resolved Cell ports and frozen witnesses. Each mode rejects a native entry mapped to the wallet input. The maker's cancellation creates a new native output and executes no native Lock. It stays on the external path.

## Reproduce

Run `./scripts/check.sh` for offline verification and `./scripts/node.sh` for a fresh deployment with the [node prerequisites](SIGNED_NODE.md#reproduce). Each fresh run checks the actual hash order it obtains. The saved pair covers both orders. Upstream ELF bytes are omitted from the archived deployments and restored from the pinned build. The [ledger replay](../tests/support/native_ledger/mixed.rs) checks deployment hashes, independent layouts, the exact input graph, single consumption, balances, recipients, the negative proposals and actual VM cycles. The [signature replay](../node/src/receipts/mixed.rs) recovers wallet identities for the five committed application transactions and five re-signed controls per run.

The local node supplies test funding and the application transactions pay zero fees. This test establishes no mainnet inclusion, client support, token transfer or automatic Recipe guarantee. Each migration needs its own executable and authorization review.
