# Filling original and native orders with an existing asset

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/8ae681b2020bd88a81db93f938a6be355a328446/docs/TOKEN_ORDERS.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

The issuer creates a token balance **before** the makers post their orders. Alice uses the upstream Rust order Lock. Bob uses the [typed native Lock](../src/native.cell). The buyer can settle both in one transaction using that existing balance. Neither maker nor the issuer signs the fill. Both makers later spend their proceeds together.

We executed this sequence twice with fresh keys on disposable CKB 0.207.0 chains. Each deployment included two different asset programs. [Run A](tokens.json) and [run B](tokens-repeat.json) each contain two setup transactions, eight signed application commits and fourteen rejected dry runs. [Ledger A](token-ledger.json) and [ledger B](token-ledger-repeat.json) reproduce their own complete transactions and exact cycles.

## Asset programs

| Program | ELF bytes | SHA-256 | Role |
| --- | ---: | --- | --- |
| [Original SDK test binary](https://github.com/nervosnetwork/ckb-sdk-rust/blob/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce/src/test-data/simple_udt) | 1,696 | `b1a962cb43d88e777d9df0aa4e67270ee758d9abdd18b1c56b106a5eed149af9` | Used unchanged. The [Fiber dependency](https://github.com/nervosnetwork/fiber-scripts/blob/6bfcebfb62f2eee2af2cec881eaa795595268c58/deps/simple_udt) at the compared revision has the same bytes. |
| [Nervina sample](https://github.com/nervina-labs/ckb-dex-contract/blob/87ad26c74958bbc95d458df9133cdc32bfcd386d/contracts/sudt/src/main.rs) | 26,752 | `76ce43ec72d763172b1e482495bcd9ec68199b27895a67ef79d22ab0c38a2a83` | Same source built for execution without atomic instructions. This creates a distinct deployment identity. |

The [original upstream suite](ORDER_LOCK.md) still uses its default release build. Our first issuance attempt with that 18,840-byte sample token (SHA-256 `7ae85d7a636c014cc3d3262e6e56257b9eb1f4473ab8aef1630450bd7da6ecd4`) stopped at `Outputs[0].Type` with `InvalidInstruction` at PC `0x13fa6`. The instruction word `0x140a35af` decodes as `lr.d.aq`. The [build script](../scripts/reference.sh) preserves that benchmark and builds a separate signed-test ELF with `-C target-feature=-a` and C target `rv64imc`. The DEX Lock remains unchanged. The experiments make no deployment identity claim about existing mainnet assets.

### Reproducing the signed deployment

The no-A build retained Cargo source paths in panic strings. The [initial experiments](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/27482e2da393f1a4e153cf0286fce3740d60b0e8/docs) used a 26,888-byte build with SHA-256 `62a9b1b350b8d89ed57e8e5356a213cf787692a49776ef3b60e79c3802fc4a11`. [CI](https://github.com/CellScript-Labs/cellscript-nervina-dex/actions/runs/49018643585) produced `e3581eda9fa7b75185a13884063422fd7e102dcdb6d3a79e355d5632ffad846d` from the same source. Mapping only the local Cargo home to the runner prefix reproduced that hash. The signed replay rejected it before inserting the deployment.

The build now remaps the Cargo home to `/cargo` only for the separate currency build and checks the resulting SHA-256. Two different Cargo homes reproduced the same complete ELF. We reran both deployments, each with both currencies, fresh keys, signatures, node observations and VM comparisons. The revised deployment changes the currency identity. The older results remain in Git.

## Amounts and authority

The price is `2^72 + 19`, or 4,722,366,482,869,645,213,715 raw units. It exercises both halves of a u128. The old order stores a serialized maker Lock, setup 2, the big-endian price and the currency Type hash. The native order stores the maker's full Script hash, setup 2, a little-endian price and the same Type hash. All token Cells carry 16 little-endian bytes.

| Transaction | Authority and effect |
| --- | --- |
| Issue | The issuer signs. The buyer receives 500 CKB and twice the price plus 12,345 units. |
| Post | Alice and Bob each sign for a separate 500 CKB input. Both posted orders are untyped. |
| Fill | Inputs 0 and 1 are the original and native orders. Input 2 is the buyer's token Cell. Outputs 0 and 1 each pay the corresponding maker 200 CKB and exactly the quoted token amount. The buyer receives 1,100 CKB and 12,345 units. |
| Transfer proceeds | Both makers sign. They retain 200 CKB each. Alice sends one unit to Bob. The buyer's change remains unspent. |

All three fill outputs retain the identical currency Type. Only issuance uses the issuer input. At fill, the two empty order witnesses are followed by an 85-byte standard wallet WitnessArgs. The [graph check](../tests/support/native_ledger/tokens.rs) verifies resolved outpoints, balances, payment positions, token identity, exact layouts, each group and total cycles. It checks exact supply equality for this flow. A token's general rules may also permit burns. The [signature check](../node/src/receipts/tokens.rs) independently recovers all six positive and six control signatures per asset per run.

## Rejected proposals

Each signed shortfall moves the missing unit to buyer change. The wrong-unit controls retain the Type program and substitute a different issuer argument. The excess-supply control pays both makers the correct price, then gives one extra unit to the buyer.

| Change | Group | Expected exit |
| --- | --- | ---: |
| One unit short for Alice | Original order, input 0 | 12 |
| One unit short for Bob | Native order, input 1 | 5 |
| Wrong currency identity for Alice | Original order, input 0 | 11 |
| Wrong currency identity for Bob | Native order, input 1 | 5 |
| Increase supply by one | Token Type, input 2 | SDK −52, Nervina 13 |
| Omit buyer signature | Wallet, input 2 | −2 |
| Omit Bob's transfer signature | Wallet, input 1 | −2 |

## Costs and reproduction

| Fill | Bytes | Original Lock | Native Lock | Currency Type | Wallet | Total cycles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SDK, A | 1,087 | 45,272 | 16,822 | 7,181 | 1,717,744 | 1,787,019 |
| Nervina, A | 1,087 | 45,272 | 16,838 | 26,278 | 1,727,466 | 1,815,854 |
| SDK, B | 1,087 | 45,272 | 16,822 | 7,181 | 1,703,424 | 1,772,699 |
| Nervina, B | 1,087 | 45,272 | 16,822 | 26,278 | 1,693,337 | 1,781,709 |

In Nervina A the original order Lock hash begins with `160a` and the owner hash in the native order begins with `167f`. Only that pair shares the first byte. The native Lock scans the signer hashes and checks each against its owner. A [controlled test](../tests/support/orders.rs) varies one byte of a helper Lock argument. With the same terms, Script identity, transaction size and successful outcome, the first mismatching byte moves from position 0 to 1. The native group uses 14,966 and 14,982 cycles. This reproduces the 16-cycle increment without any compiler change. It does not explain an earlier 15-cycle variation inside the separate Rust currency program.

The [two-mode bundle check](../research/mixed-bundle/) separately reconstructs both run A fills with the original asset Type, wallet witnesses and all four dependencies. It admits only the native Lock artifact.

Follow [the repository setup](../README.md#reproduce) and run `./scripts/check.sh`. For fresh issuance and settlement, use `./scripts/node.sh` with the [node prerequisites](SIGNED_NODE.md#reproduce). The setup uses isolated test funding and zero fees. Archived deployment data omits all three programs. Offline verification requires the pinned local files and does not establish inclusion. No token Type has been translated in this study.
