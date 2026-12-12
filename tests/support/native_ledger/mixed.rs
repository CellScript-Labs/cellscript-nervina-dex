// SPDX-License-Identifier: MIT
//! Resolve all outputs and measure the actual Lock groups on the signed transactions.
use super::*;

const CKB: u64 = 100_000_000;
const PRINCIPAL: u64 = 500 * CKB;
const PRICE: u64 = 20 * CKB;

fn graph(r: &Value) -> Value {
    assert_eq!(r["genesis"], "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5");
    let mut ctx = ledger();
    let programs = [fs::read("target/dex-lock").unwrap(), fs::read("target/artifacts/native.elf").unwrap()];
    let mut setup = r["deployment"]["tx"].clone();
    for (i, elf) in programs.iter().enumerate() {
        assert_eq!(r["sha256"][i], format!("0x{}", hex::encode(Sha256::digest(elf))));
        assert!(setup["outputs_data"][i].is_null());
        setup["outputs_data"][i] = json!(format!("0x{}", hex::encode(elf)));
    }
    let deployment = tx(&setup);
    insert(&mut ctx, &r["deployment"], &deployment);
    assert_eq!(deployment.outputs().len(), 5);
    let accounts = deployment.outputs();
    let alice = accounts.get(2).unwrap().lock();
    let bob = accounts.get(3).unwrap().lock();
    let buyer = accounts.get(4).unwrap().lock();
    assert!(alice != bob && alice != buyer && bob != buyer);
    let balance = u64::from(accounts.get(4).unwrap().capacity());
    let legacy = tx(&r["legacy"]["tx"]);
    let native = tx(&r["posted"]["tx"]);
    let filled = tx(&r["filled"]["tx"]);
    let renewed = tx(&r["renewed"]["tx"]);
    let old = legacy.outputs().get(0).unwrap().lock();
    let new = native.outputs().get(0).unwrap().lock();
    let replacement = renewed.outputs().get(0).unwrap().lock();
    for (script, i, owner) in [(&old, 0, &alice), (&new, 1, &bob), (&replacement, 1, &alice)] {
        assert_eq!(script.code_hash(), packed::CellOutput::calc_data_hash(&Bytes::copy_from_slice(&programs[i])));
        assert_eq!(script.hash_type().as_slice(), &[4]);
        let expected = if i == 0 {
            [owner.as_slice(), &[0], &(PRICE as u128).to_be_bytes()].concat()
        } else {
            [owner.calc_script_hash().as_slice(), &[0], &(PRICE as u128).to_le_bytes(), &[0; 32]].concat()
        };
        assert_eq!(script.args().raw_data().as_ref(), expected);
    }
    let at = |t: &TransactionView, i| packed::OutPoint::new(t.hash(), i);
    let principal = PRINCIPAL;
    let total = principal + PRICE;
    let remaining = balance - 2 * PRICE;
    let mut stages = json!({});
    let mut used = std::collections::HashSet::new();
    for (stage, inputs, outputs, programs_used) in [
        ("legacy", vec![at(&deployment, 2)], vec![(&old, principal), (&old, principal), (&alice, principal)], vec![]),
        ("posted", vec![at(&deployment, 3)], vec![(&new, principal), (&bob, principal)], vec![]),
        (
            "filled",
            vec![at(&legacy, 0), at(&native, 0), at(&deployment, 4)],
            vec![(&alice, total), (&bob, total), (&buyer, remaining)],
            vec![0, 1],
        ),
        ("renewed", vec![at(&legacy, 1), at(&legacy, 2)], vec![(&replacement, principal), (&alice, principal)], vec![0]),
        ("settled", vec![at(&renewed, 0), at(&filled, 2)], vec![(&alice, total), (&buyer, remaining - PRICE)], vec![1]),
    ] {
        let signed = tx(&r[stage]["tx"]);
        assert_eq!(signed.inputs().into_iter().map(|v| v.previous_output()).collect::<Vec<_>>(), inputs);
        assert!(inputs.iter().all(|v| used.insert(v.clone())));
        assert_eq!(signed.witnesses().len(), inputs.len());
        assert_eq!(signed.outputs().len(), outputs.len());
        for ((cell, data), (lock, capacity)) in signed.outputs_with_data_iter().zip(outputs) {
            assert!(data.is_empty() && cell.type_().is_none());
            assert_eq!(cell.lock(), *lock);
            assert_eq!(u64::from(cell.capacity()), capacity);
        }
        let cycles = verify(&ctx, &signed, &r[stage]);
        let wallet = ctx.get_cell(inputs.last().unwrap()).unwrap().0.lock();
        let wallet_cycles =
            cost_trace::measure(&ctx, &signed, &wallet, ScriptGroupType::Lock, LIMIT).authoritative_cycles.unwrap();
        let mut sum = wallet_cycles;
        let mut orders = vec![];
        for (slot, index) in programs_used.into_iter().enumerate() {
            let lock = ctx.get_cell(&inputs[slot]).unwrap().0.lock();
            let costs = observe(&ctx, &signed, &lock, ScriptGroupType::Lock, &programs[index], true);
            sum += costs["group_cycles"].as_u64().unwrap();
            orders.push(costs);
        }
        assert_eq!(cycles, sum);
        stages[stage] =
            json!({"tx_bytes":signed.data().as_slice().len(),"cycles":cycles,"wallet_cycles":wallet_cycles,"orders":orders});
        insert(&mut ctx, &r[stage], &signed);
    }

    let secp = buyer.code_hash();
    let first_old = old.calc_script_hash() < new.calc_script_hash();
    let swapped = if first_old { (0, old.code_hash(), 6) } else { (1, new.code_hash(), 5) };
    let bad = &r["rejected"];
    assert_eq!(bad.as_object().unwrap().len(), 7);
    for (name, stage, (index, hash, exit)) in [
        ("old_short", "filled", (0, old.code_hash(), 7)),
        ("native_short", "filled", (1, new.code_hash(), 5)),
        ("swapped", "filled", swapped),
        ("no_buyer", "filled", (2, secp.clone(), -2)),
        ("no_maker", "renewed", (0, old.code_hash(), 6)),
        ("unsigned_maker", "renewed", (1, secp, -2)),
        ("renewed_short", "settled", (0, new.code_hash(), 5)),
    ] {
        let result = &bad[name]["result"];
        assert_eq!(
            result["expected"],
            json!({"source":format!("Inputs[{index}].Lock"),"data_hash":format!("0x{}",hex::encode(hash.as_slice())),"error_code":exit})
        );
        assert_eq!(result["status"], "rejected");
        assert_eq!(result["matched_expected"], true);
        let mut expected = r[stage]["tx"].clone();
        let last = expected["inputs"].as_array().unwrap().len() - 1;
        match name {
            "no_buyer" | "unsigned_maker" => expected["witnesses"][last] = json!("0x"),
            "swapped" => expected["outputs"].as_array_mut().unwrap().swap(0, 1),
            "no_maker" => {
                expected["inputs"][1] = r["settled"]["tx"]["inputs"][1].clone();
                expected["outputs"][1] = r["filled"]["tx"]["outputs"][2].clone();
            }
            _ => {
                expected["outputs"][index]["capacity"] = json!(format!("0x{:x}", total - 1));
                let change = if stage == "settled" { remaining - PRICE } else { remaining };
                expected["outputs"][last]["capacity"] = json!(format!("0x{:x}", change + 1));
            }
        }
        if !matches!(name, "no_buyer" | "unsigned_maker") {
            expected["witnesses"][last] = bad[name]["tx"]["witnesses"][last].clone();
        }
        assert_eq!(expected, bad[name]["tx"]);
        rejects(&ctx, tx(&expected), result);
    }
    stages["swapped_first_input"] = json!(if first_old { 0 } else { 1 });
    stages
}

#[test]
#[ignore = "requires a fresh mixed deployment"]
fn fresh() {
    let path = std::path::PathBuf::from(std::env::var("RUN_DIR").unwrap());
    let result = graph(&serde_json::from_slice(&fs::read(path.join("mixed-signed.json")).unwrap()).unwrap());
    fs::write(path.join("mixed-ledger.json"), serde_json::to_string_pretty(&result).unwrap() + "\n").unwrap();
}

#[test]
fn spends_and_both_rejection_orders() {
    for (evidence, measurements, first) in [
        (include_str!("../../../docs/mixed-signed.json"), include_str!("../../../docs/mixed-ledger.json"), 0),
        (include_str!("../../../docs/mixed-alternate.json"), include_str!("../../../docs/mixed-alternate-ledger.json"), 1),
    ] {
        let measured = graph(&serde_json::from_str(evidence).unwrap());
        assert_eq!(measured["swapped_first_input"], first);
        assert_eq!(measured, serde_json::from_str::<Value>(measurements).unwrap());
    }
}
