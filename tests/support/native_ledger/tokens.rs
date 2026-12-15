// SPDX-License-Identifier: MIT
//! Check zero-fee CKB balances, token balances and independent script groups.
use super::*;

const CKB: u64 = 100_000_000;
const PRICE: u128 = (1 << 72) + 19;
const REST: u128 = 12345;
const SUPPLY: u128 = PRICE * 2 + REST;

fn balances(transaction: &TransactionView, currency: &packed::Script, expected: &[(&packed::Script, u64, u128)]) -> u128 {
    assert_eq!(transaction.outputs().len(), expected.len());
    let mut sum = 0u128;
    for ((cell, bytes), (lock, capacity, units)) in transaction.outputs_with_data_iter().zip(expected) {
        assert_eq!(u64::from(cell.capacity()), *capacity * CKB);
        assert_eq!(cell.lock(), **lock);
        assert_eq!(cell.type_().to_opt().as_ref(), Some(currency));
        let n = u128::from_le_bytes(bytes.as_ref().try_into().unwrap());
        assert_eq!(n, *units);
        sum = sum.checked_add(n).unwrap();
    }
    sum
}

fn replay_tokens(r: &Value, token_file: &str, supply_exit: i32) -> Value {
    let mut ctx = ledger();
    let code = [fs::read("target/dex-lock").unwrap(), fs::read("target/artifacts/native.elf").unwrap(), fs::read(token_file).unwrap()];
    let mut deployment = r["deployment"]["tx"].clone();
    for (i, elf) in code.iter().enumerate() {
        assert_eq!(r["sha256"][i], format!("0x{}", hex::encode(Sha256::digest(elf))));
        assert!(deployment["outputs_data"][i].is_null());
        deployment["outputs_data"][i] = json!(format!("0x{}", hex::encode(elf)));
    }
    let setup = tx(&deployment);
    insert(&mut ctx, &r["deployment"], &setup);
    let a = setup.outputs().get(3).unwrap().lock();
    let b = setup.outputs().get(4).unwrap().lock();
    let issuer = setup.outputs().get(5).unwrap().lock();
    let mint = tx(&r["issued"]["tx"]);
    let buyer = mint.outputs().get(0).unwrap().lock();
    let currency = mint.outputs().get(0).unwrap().type_().to_opt().unwrap();
    let accounts = [&a, &b, &issuer, &buyer];
    assert_eq!(accounts.iter().map(|s| s.calc_script_hash()).collect::<std::collections::HashSet<_>>().len(), 4);
    let code_hash = |i: usize| packed::CellOutput::calc_data_hash(&Bytes::copy_from_slice(&code[i]));
    assert_eq!(currency.code_hash(), code_hash(2));
    assert_eq!(currency.hash_type().as_slice(), &[4]);
    assert_eq!(currency.args().raw_data(), issuer.calc_script_hash().as_bytes());
    assert_eq!(mint.outputs().len(), 2);
    assert_eq!(mint.outputs().get(1).unwrap().lock(), issuer);
    assert!(mint.outputs().get(1).unwrap().type_().is_none());
    assert_eq!(u64::from(mint.outputs().get(0).unwrap().capacity()), 500 * CKB);
    assert_eq!(mint.outputs_data().get(0).unwrap().raw_data().as_ref(), SUPPLY.to_le_bytes());
    let unit = currency.calc_script_hash();
    let post = tx(&r["posted"]["tx"]);
    assert_eq!(post.outputs().len(), 2);
    let old = post.outputs().get(0).unwrap().lock();
    let new = post.outputs().get(1).unwrap().lock();
    for (i, order) in [&old, &new].into_iter().enumerate() {
        let cell = post.outputs().get(i).unwrap();
        assert_eq!(u64::from(cell.capacity()), 500 * CKB);
        assert!(cell.type_().is_none() && post.outputs_data().get(i).unwrap().raw_data().is_empty());
        assert_eq!(order.code_hash(), code_hash(i));
        assert_eq!(order.hash_type().as_slice(), &[4]);
    }
    assert_eq!(old.args().raw_data().as_ref(), [a.as_slice(), &[2], &PRICE.to_be_bytes(), unit.as_slice()].concat());
    assert_eq!(
        new.args().raw_data().as_ref(),
        [b.calc_script_hash().as_slice(), &[2], &PRICE.to_le_bytes(), unit.as_slice()].concat()
    );
    let fill = tx(&r["filled"]["tx"]);
    let spend = tx(&r["transferred"]["tx"]);
    assert!(fill.witnesses().get(0).unwrap().raw_data().is_empty() && fill.witnesses().get(1).unwrap().raw_data().is_empty());
    assert_eq!(balances(&fill, &currency, &[(&a, 200, PRICE), (&b, 200, PRICE), (&buyer, 1100, REST)]), SUPPLY);
    assert_eq!(balances(&spend, &currency, &[(&a, 200, PRICE - 1), (&b, 200, PRICE + 1)]) + REST, SUPPLY);
    let at = |parent: &TransactionView, i| packed::OutPoint::new(parent.hash(), i);
    let mut steps = json!({});
    for (name, transaction, inputs) in [
        ("issued", &mint, vec![at(&setup, 5)]),
        ("posted", &post, vec![at(&setup, 3), at(&setup, 4)]),
        ("filled", &fill, vec![at(&post, 0), at(&post, 1), at(&mint, 0)]),
        ("transferred", &spend, vec![at(&fill, 0), at(&fill, 1)]),
    ] {
        assert_eq!(transaction.inputs().into_iter().map(|v| v.previous_output()).collect::<Vec<_>>(), inputs);
        assert_eq!(transaction.witnesses().len(), inputs.len());
        let cycles = verify(&ctx, transaction, &r[name]);
        let mut wallets = 0;
        let mut groups = json!({});
        for input in &inputs {
            let lock = ctx.get_cell(input).unwrap().0.lock();
            if lock == old || lock == new {
                let i = usize::from(lock == new);
                groups[["old", "native"][i]] = observe(&ctx, transaction, &lock, ScriptGroupType::Lock, &code[i], true);
            } else {
                assert_eq!(lock == issuer, name == "issued");
                wallets += cost_trace::measure(&ctx, transaction, &lock, ScriptGroupType::Lock, LIMIT).authoritative_cycles.unwrap();
            }
        }
        if name != "posted" {
            groups["currency"] = observe(&ctx, transaction, &currency, ScriptGroupType::Type, &code[2], true);
        }
        let total = groups.as_object().unwrap().values().map(|v| v["group_cycles"].as_u64().unwrap()).sum::<u64>();
        assert_eq!(total + wallets, cycles);
        steps[name] = json!({"cycles":cycles,"tx_bytes":transaction.data().as_slice().len(),"wallet_cycles":wallets,"groups":groups});
        insert(&mut ctx, &r[name], transaction);
    }

    let rejected = &r["rejected"];
    assert_eq!(rejected.as_object().unwrap().len(), 7);
    for (name, location, hash, exit) in [
        ("short_old", "Inputs[0].Lock", old.code_hash(), 12),
        ("short_native", "Inputs[1].Lock", new.code_hash(), 5),
        ("wrong_old_unit", "Inputs[0].Lock", old.code_hash(), 11),
        ("wrong_native_unit", "Inputs[1].Lock", new.code_hash(), 5),
        ("excess_supply", "Inputs[2].Type", currency.code_hash(), supply_exit),
        ("missing_buyer", "Inputs[2].Lock", buyer.code_hash(), -2),
        ("missing_maker", "Inputs[1].Lock", b.code_hash(), -2),
    ] {
        let attempt = &rejected[name];
        let result = &attempt["result"];
        assert_eq!(result["status"], "rejected");
        assert_eq!(result["matched_expected"], true);
        assert_eq!(
            result["expected"],
            json!({"source":location,"data_hash":format!("0x{}",hex::encode(hash.as_slice())),"error_code":exit})
        );
        let mut body = r[if name == "missing_maker" { "transferred" } else { "filled" }]["tx"].clone();
        if name == "missing_maker" {
            body["witnesses"][1] = json!("0x");
        } else if name == "missing_buyer" {
            body["witnesses"][2] = json!("0x");
        } else {
            body["witnesses"][2] = attempt["tx"]["witnesses"][2].clone();
            if name.starts_with("wrong_") {
                body["outputs"][usize::from(name == "wrong_native_unit")]["type"]["args"] =
                    json!(format!("0x{}", hex::encode(buyer.calc_script_hash().as_slice())));
            } else {
                if name.starts_with("short_") {
                    body["outputs_data"][usize::from(name == "short_native")] =
                        json!(format!("0x{}", hex::encode((PRICE - 1).to_le_bytes())));
                }
                body["outputs_data"][2] = json!(format!("0x{}", hex::encode((REST + 1).to_le_bytes())));
            }
        }
        assert_eq!(attempt["tx"], body);
        rejects(&ctx, tx(&body), result);
    }
    steps
}

fn run(report: Value) -> Value {
    assert_eq!(report["genesis"], "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5");
    json!({
      "nervina":replay_tokens(&report["nervina"],"target/sudt",13),
      "translated":replay_tokens(&report["translated"],"target/artifacts/sudt.elf",13),
      "standard":replay_tokens(&report["standard"],".deps/ckb-sdk-rust/src/test-data/simple_udt",-52)
    })
}
#[test]
#[ignore = "requires fresh node receipts"]
fn fresh() {
    let dir = std::path::PathBuf::from(std::env::var("RUN_DIR").unwrap());
    let rows = run(serde_json::from_slice(&fs::read(dir.join("tokens.json")).unwrap()).unwrap());
    fs::write(dir.join("token-ledger.json"), serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
}

#[test]
fn both_currency_ledgers() {
    for (raw, expected) in [
        (include_str!("../../../docs/tokens.json"), include_str!("../../../docs/token-ledger.json")),
        (include_str!("../../../docs/tokens-repeat.json"), include_str!("../../../docs/token-ledger-repeat.json")),
    ] {
        let observed = run(serde_json::from_str(raw).unwrap());
        assert_eq!(observed, serde_json::from_str::<Value>(expected).unwrap());
    }
}
