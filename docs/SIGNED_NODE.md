# Signed CKB settlement and cancellation

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/8ae681b2020bd88a81db93f938a6be355a328446/docs/SIGNED_NODE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

This page records the two original-layout programs. The [node experiment](../node/src/main.rs) now also executes the [typed order Lock](NATIVE_ORDERS.md) on a fresh local CKB integration chain. The [node pin](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea) is 0.207.0. [The recorded run](signed.json) used executable SHA-256 `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. The pinned [integration spec](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/test/template/specs/integration.toml) uses dummy mining and zero cellbase maturity. The pool allows zero fees. All RPC and P2P listeners are local. The test never reads a wallet.

## Reproduce

Install the [project prerequisites](../README.md#reproduce). A local node build also needs Rust 1.95.0 and the [CKB build prerequisites](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea). Run from this checkout.

```bash
rustup toolchain install 1.95.0 --profile minimal
./scripts/node.sh
```

Alternatively set `CKB_BIN` to a trusted local executable built from that revision. The recorded experiment used this option. The script checks the full repository pin, the executable's reported version and short commit, and records its SHA-256. Binary digests can vary between builds. Every run starts a fresh node under `target/devnet.*`, writes `native-signed.json` and `native-ledger.json` there and shuts it down. Two clean chain runs reproduced the verdicts. Fresh keypairs, cellbases, block and transaction hashes and signature verification costs vary.

## Transactions

For each program the miner's always-success test funds cover the code deployment and two independent secp256k1 accounts. Order identity uses the exact program data hash with `data2`. All three subsequent transactions use the chain's genesis secp256k1-blake160-sighash-all dep group. The [signing rule](https://docs.nervos.org/docs/how-tos/how-to-sign-a-tx) here covers a single secp input per group and no extra witnesses. A recoverable 65-byte signature goes in the corresponding WitnessArgs Lock field.

| Step | Expected observation | Rust | CellScript |
| --- | --- | --- | --- |
| Maker signs two 500 CKB orders and 500 CKB change | Committed | Yes | Yes |
| Buyer signs a payment one shannon short | Dry run rejects at input 0, order Lock | 7 | 5 |
| Unsigned exact payment | Dry run rejects at input 1, buyer Lock | −2 | −2 |
| Buyer signs payment of principal plus 20 CKB | Committed, owner receives 520 CKB | Yes | Yes |
| Unsigned cancellation | Dry run rejects at input 1, owner Lock | −2 | −2 |
| Owner signs cancellation of the second order | Committed, owner receives 1,000 CKB including the change input | Yes | Yes |

Each valid transaction runs through `dry_run_transaction` and `send_transaction`. The test mines blocks, checks the committed transaction hash and witnesses, reads every output with its expected bytes and confirms the inputs are no longer live. Each negative case is a dry run checked against the specific Lock group, code hash and exit. The reported cycles include the other groups and variable signature costs. Use [the isolated group comparison](ORDER_LOCK.md) for costs.

## Independent checks and remaining scope

`./scripts/check.sh` runs the [receipt test](../node/src/receipts.rs). It rebuilds both deployment transactions from the two verified local ELF files. Both deployment data fields are null in the saved evidence to avoid redistributing upstream code. The test recalculates all eight transaction hashes, recovers the six signing public keys, checks their Lock arguments and verifies the order dependencies and payouts. Offline replay cannot independently attest chain inclusion. Use the live run for that.

This exercises CKB settlement and cancellation with the real signature Lock. The posted Cells carry no token Type. No token transfer, NFT ownership, order book, exchange fairness, mainnet deployment or ProtocolBundle assurance is established.
