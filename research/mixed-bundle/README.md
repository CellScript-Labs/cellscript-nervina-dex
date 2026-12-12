# A native order can share a transaction with an upstream order

The [signed mixed DEX study](../../docs/MIXED_ORDERS.md) produced two independent fills involving both the original Rust Lock and the typed native Lock. The buyer later spends a replacement order on each chain. The [asset study](../../docs/TOKEN_ORDERS.md) adds one mixed settlement for each of two existing currencies. All six transactions have one executable CellScript group. Every physical witness is retained as raw bytes. The native program gets its terms from the input Lock arguments.

| Receipt | Native Lock input | Witness byte lengths | Developer | Architect |
| --- | ---: | --- | --- | --- |
| A, joint fill | 1 | 0, 0, 85 | 747 bytes equal | 747 bytes equal |
| A, replacement fill | 0 | 0, 85 | 549 bytes equal | 549 bytes equal |
| B, joint fill | 1 | 0, 0, 85 | 747 bytes equal | 747 bytes equal |
| B, replacement fill | 0 | 0, 85 | 549 bytes equal | 549 bytes equal |
| SDK token, A | 1 | 0, 0, 85 | 1,087 bytes equal | 1,087 bytes equal |
| Nervina token, A | 1 | 0, 0, 85 | 1,087 bytes equal | 1,087 bytes equal |

[The replay](src/main.rs) resolves inputs from the committed parent outputs. The Recipe binds their order and the output ports. Each ProtocolBundle uses the native Lock at the correct input, the actual code Cell and the exact script including the maker's arguments. It binds the already signed bytes as a single construction operation. The [generated SDK checks](check.mjs) exercise both admissions and confirm zero bytes of application witness for the order. They also inspect the price and unit in each 81-byte argument.

The [results](evidence.json) cover both assurance modes. Each rejects all six attempts to bind the native entry to the wallet input and all sixteen single-slot edits under unchanged commitments. Passing a compiled-source report to the independent materializer fails. A compiled-source report also fails with the independent digest.

## Boundaries

- The order's construction role packs already supplied witness bytes. It cannot sign for the external wallet. The original Rust Lock, wallet and external token Types have no CellScript artifact in this bundle. Their actual behavior is checked by [signature recovery](../../node/src/receipts/mixed.rs) and [CKB-VM execution](../../tests/support/native_ledger/mixed.rs).
- The cancellation and repost only **creates** the native order. A Lock on a new output has no spending entry in that transaction. We deliberately leave it out of these six checked projections. The original maker's [pre-signing check](../../node/src/mixed.rs) and the actual node enforce their respective parts. Treating the output as an executing native Lock would misstate the assurance.
- The development ProtocolBundle requires an admitted direct artifact. A transaction that runs only external programs can still be constructed and signed outside that route. Raw transport does not grant a proof about any external program.
- The native ELF at this [development pin](compiler.rev) matches both deployments byte for byte. The [frame optimization](../entry-frame/) produces a different ELF. Use that program only with its own deployment references.

## Reproduce

This optional test uses the [compiler revision](compiler.rev) and [CKB SDK revision](sdk.rev). The compiler revision may be unavailable in a public clone. The public CI tests the signed VM records on the public compiler pin. Use the repository prerequisites and Node 22.18 or later.

```bash
./scripts/check.sh
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The script exports the pinned commits to disposable directories below `target`, compiles the two builders and compares the full evidence file. It does not submit any transactions. The build setup and admission helpers adapt the MIT-licensed [Co-Build pilot](https://github.com/CellScript-Labs/cellscript-cobuild/tree/b6193d6cbd96a90a421d0d40a0239efa633f5a27/research/mixed-bundle). Each repository carries the code it needs.
