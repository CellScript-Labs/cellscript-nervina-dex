# Native terms and existing orders

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/8ae681b2020bd88a81db93f938a6be355a328446/docs/NATIVE_ORDERS.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

Use [the typed Lock](../src/native.cell) for the new research deployment. Its arguments bind the maker, setup flags, quoted amount and payment asset at posting time. A taker cannot select new terms by writing a witness. For [the original ABI](../src/order.cell), continue to supply the serialized maker Script and big-endian price. Existing orders remain governed by the deployed Lock. Moving to a new identity requires an authorized spend, such as a cancellation and a new posting, with separate attention to atomicity.

[The mixed-deployment study](MIXED_ORDERS.md) executes one joint fill and one atomic cancellation and repost on each of two local chains. It also verifies the new order in a later spend.

## Native format

| Offset | Length | Source field | Meaning |
| ---: | ---: | --- | --- |
| 0 | 32 | `owner: Hash` | Script hash of the complete maker Lock |
| 32 | 1 | `setup: u8` | 0 or 4 for CKB, 2 or 6 for tokens |
| 33 | 16 | `quote: u128` | Unsigned price, little-endian |
| 49 | 32 | `unit: Hash` | Token Type script hash, all zero for CKB |

All fields use `lock_args`. Exact 81-byte length is required. The SDK test checks that the generated Lock entry consumes zero witness bytes. The wallet still signs its own input. The [posting code](../node/src/main.rs) currently serializes the fixed fields explicitly. The order commits to the maker by full Script hash, so the caller must retain the actual payment Script. This assumes the standard hash identity relation. The original embedded Script can be recovered directly from the old order.

The Lock checks the setup before permitting cancellation by a maker input. For a fill it selects the first matching order input and the corresponding payment output, compares the recipient and checks the price. Setup 0 requires the principal plus the quote. Setup 4 compares directly to the quote. Token modes require the specified Type hash, 16 data bytes and at least the quoted token amount. Token issuance and conservation still require the corresponding token Type. Existing same-Lock grouping behavior is preserved.

## Matched business cases

[The mapped corpus](native-orders.json) takes 25 business requests directly from [the original 29-case set](orders.json). It executes the upstream, compatible and native Locks separately using the same synthetic fixture generator. All three accept 11 and reject 14. All 14 rejection codes differ between upstream and native. The [exact exit study](../research/failure-abi/) remains a separate interoperability test.

Invalid embedded Script encoding, short price, truncated optional unit and tolerated trailing bytes test the old parser only. Six separate native rejections cover empty arguments, a truncated owner, price or unit, trailing bytes and a nonzero token identifier for a CKB payment. None contributes to the 25-case denominator. The synthetic helper Locks and token Types do not verify owner signatures or token conservation.

| Selected Lock | Sum of group cycles across 25 cases | ELF bytes | Maximum observed stack bytes | Maximum touched guest page bytes | Code Cell minimum with the fixture Lock, CKB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust | 828,399 | 12,816 | 1,472 | 557,056 | 12,877 |
| CellScript, original layout | 799,120 | 6,464 | 5,008 | 20,480 | 6,525 |
| CellScript, native terms | 235,916 | 6,640 | 8,624 | 24,576 | 6,701 |

The native Lock uses fewer cycles on all 25 cases, down 70.5% in aggregate against the compatible implementation. Both use compiler `1f465296`. This measures a design and encoding change. The typed source is 35 lines and 1,561 bytes versus 93 lines and 3,216 bytes, counting comments and whitespace. The ELF grows by 176 bytes and observed stack by 3,616. Touched pages and stack measure different resources. The node deployment reserves ELF length plus 100 CKB.

## Signed execution

The [three-profile run](native-signed.json) deploys each Lock on an isolated CKB 0.207.0 node. The maker signs a posting of two 500 CKB orders. A buyer pays the first at a price of 20 CKB. The maker cancels the second. Each deployment uses fresh owners and a separate code Cell. The [independent replay](../tests/support/native_ledger.rs) restores omitted code, resolves the genesis secp256k1 dep group, checks capacity, verifies the submitted transactions and measures the actual script groups. The [signature check](../node/src/receipts.rs) independently recovers both wallet identities and reconstructs the posted terms.

| Profile | Posting bytes | Fill order cycles | Cancel order cycles | Fill total cycles | Cancel total cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust | 709 | 39,139 | 24,279 | 1,757,327 | 1,734,349 |
| CellScript, original layout | 709 | 48,883 | 30,216 | 1,779,328 | 1,766,301 |
| CellScript, native terms | 691 | 12,002 | 9,370 | 1,716,812 | 1,729,292 |

[Group measurements](native-ledger.json) include wallet costs. The application spends have zero fee. Both fills and cancellations use an empty witness at 0 and a standard wallet signature at 1. Every profile rejects a re-signed one-shannon shortfall and the two missing wallet signatures. These nine application commits and nine rejections cover CKB settlement. The [separate asset study](TOKEN_ORDERS.md) supplies signed token settlement.

Run `./scripts/check.sh` with the [project prerequisites](../README.md#reproduce). For fresh keypairs, follow the [node setup](SIGNED_NODE.md#reproduce) and run `./scripts/node.sh`. The new deployment writes `native-signed.json` and `native-ledger.json` in the printed directory and checks both. The original [two-profile record](signed.json) remains independently checked.
