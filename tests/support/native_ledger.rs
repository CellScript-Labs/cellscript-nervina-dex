// SPDX-License-Identifier: MIT
//! Replay the three deployments with the real standard Lock and exact signed bytes.
use super::*;
use std::{fs, path::Path};

const LIMIT: u64 = 100_000_000;
const CELLBASE: &str = "f45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";
const DEP_GROUPS: &str = "9343826020c05fa36ed85c9d1c7d160f961f72368476ae040772bf8a4cb9d3ac";

fn point(hash: &str, n: u32) -> packed::OutPoint {
    packed::OutPoint::new(packed::Byte32::from_slice(&hex::decode(hash).unwrap()).unwrap(), n)
}

fn ledger() -> Context {
    let mut ctx = Context::new_with_deterministic_rng();
    let mut group = vec![];
    // Order in the pinned integration genesis dep group.
    for (index, file) in [(3, "specs/cells/secp256k1_data"), (1, "specs/cells/secp256k1_blake160_sighash_all")] {
        let bytes = ckb_system_scripts::BUNDLED_CELL.get(file).unwrap().into_owned();
        let member = point(CELLBASE, index);
        ctx.create_cell_with_out_point(member.clone(), packed::CellOutput::default(), Bytes::from(bytes));
        group.push(member);
    }
    let data: packed::OutPointVec = group.pack();
    ctx.create_cell_with_out_point(point(DEP_GROUPS, 0), packed::CellOutput::default(), data.as_bytes());
    ctx
}

fn tx(body: &Value) -> TransactionView {
    let packed: packed::Transaction = serde_json::from_value::<ckb_jsonrpc_types::Transaction>(body.clone()).unwrap().into();
    packed.into_view()
}

fn insert(ctx: &mut Context, receipt: &Value, transaction: &TransactionView) {
    assert_eq!(receipt["status"]["status"], "committed");
    assert_eq!(receipt["tx_hash"], format!("0x{}", hex::encode(transaction.hash().as_slice())));
    for (i, (cell, data)) in transaction.outputs_with_data_iter().enumerate() {
        let out = packed::OutPoint::new(transaction.hash(), i as u32);
        assert!(ctx.get_cell(&out).is_none());
        ctx.create_cell_with_out_point(out, cell, data);
    }
}

fn verify(ctx: &Context, transaction: &TransactionView, receipt: &Value) -> u64 {
    let cap = transaction
        .inputs()
        .into_iter()
        .map(|i| {
            let (cell, _) = ctx.get_cell(&i.previous_output()).unwrap();
            u64::from(cell.capacity())
        })
        .sum::<u64>();
    assert_eq!(cap, transaction.outputs().into_iter().map(|o| u64::from(o.capacity())).sum::<u64>());
    let cycles = ctx.verify_tx(transaction, LIMIT).unwrap();
    assert_eq!(receipt["cycles"], format!("0x{cycles:x}"));
    cycles
}

fn rejects(ctx: &Context, transaction: TransactionView, case: &Value) {
    let msg = ctx.verify_tx(&transaction, LIMIT).unwrap_err().to_string();
    let want = &case["expected"];
    for text in [msg.as_str(), case["reason"].as_str().unwrap()] {
        assert!(text.contains(want["source"].as_str().unwrap()), "{text}");
        assert!(text.contains(&want["data_hash"].as_str().unwrap()[2..]), "{text}");
        assert!(text.contains(&format!("error code {} ", want["error_code"])), "{text}");
    }
}

fn replay(report: Value) -> Value {
    assert_eq!(report["genesis"], "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5");
    let mut measured = vec![];
    for (profile, file) in [
        ("original", "target/dex-lock"),
        ("cellscript", "target/artifacts/order.elf"),
        ("native", "target/artifacts/native.elf"),
    ] {
        let mut ctx = ledger();
        let run = &report[profile];
        let elf = fs::read(file).unwrap();
        let mut body = run["deployment"]["tx"].clone();
        assert!(body["outputs_data"][0].is_null());
        body["outputs_data"][0] = json!(format!("0x{}", hex::encode(&elf)));
        insert(&mut ctx, &run["deployment"], &tx(&body));
        let post = tx(&run["posted"]["tx"]);
        let post_cycles = verify(&ctx, &post, &run["posted"]);
        insert(&mut ctx, &run["posted"], &post);
        let order = post.outputs().get(0).unwrap().lock();
        assert_eq!(order, post.outputs().get(1).unwrap().lock());
        assert_eq!(order.args().raw_data().len(), if profile == "native" { 81 } else { 90 });
        let mut rows = vec![];
        for (i, stage) in ["filled", "cancelled"].into_iter().enumerate() {
            let signed = tx(&run[stage]["tx"]);
            assert_eq!(signed.inputs().get(0).unwrap().previous_output(), packed::OutPoint::new(post.hash(), i as u32));
            assert!(signed.witnesses().get(0).unwrap().raw_data().is_empty());
            let mut unsigned = run[stage]["tx"].clone();
            unsigned["witnesses"][1] = json!("0x");
            rejects(&ctx, tx(&unsigned), &run[if i == 0 { "unsigned_fill" } else { "unsigned_cancel" }]);
            if i == 0 {
                let short = tx(&run["short_tx"]);
                assert_eq!(short.inputs().as_slice(), signed.inputs().as_slice());
                for j in 0..2 {
                    let a = signed.outputs().get(j).unwrap();
                    let b = short.outputs().get(j).unwrap();
                    assert_eq!(a.lock(), b.lock());
                    assert_eq!(u64::from(a.capacity()) as i128 - u64::from(b.capacity()) as i128, if j == 0 { 1 } else { -1 });
                }
                rejects(&ctx, short, &run["underpayment"]);
            }
            let cycles = verify(&ctx, &signed, &run[stage]);
            let observation = observe(&ctx, &signed, &order, ScriptGroupType::Lock, &elf, true);
            let wallet = ctx.get_cell(&signed.inputs().get(1).unwrap().previous_output()).unwrap().0.lock();
            let independent = cost_trace::measure(&ctx, &signed, &wallet, ScriptGroupType::Lock, LIMIT);
            let wallet_cycles = independent.authoritative_cycles.unwrap();
            assert_eq!(cycles, wallet_cycles + observation["group_cycles"].as_u64().unwrap());
            rows.push(json!({"stage":stage,"cycles":cycles,"wallet_cycles":wallet_cycles,"order":observation}));
            insert(&mut ctx, &run[stage], &signed);
        }
        measured.push(
            json!({"profile":profile,"posted_cycles":post_cycles,"posted_bytes":post.data().as_slice().len(),"spends":rows}),
        );
    }
    json!(measured)
}

#[test]
#[ignore = "requires a new disposable local deployment"]
fn fresh() {
    let dir = std::env::var("RUN_DIR").unwrap();
    let path = Path::new(&dir);
    let metrics = replay(serde_json::from_slice(&fs::read(path.join("native-signed.json")).unwrap()).unwrap());
    fs::write(path.join("native-ledger.json"), serde_json::to_string_pretty(&metrics).unwrap() + "\n").unwrap();
}

#[test]
fn saved_native_orders() {
    let measured = replay(serde_json::from_str(include_str!("../../docs/native-signed.json")).unwrap());
    let expected: Value = serde_json::from_str(include_str!("../../docs/native-ledger.json")).unwrap();
    assert_eq!(measured, expected);
}

#[path = "native_ledger/mixed.rs"]
mod mixed;
#[path = "native_ledger/tokens.rs"]
mod tokens;
