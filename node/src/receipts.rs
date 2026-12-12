use super::*;
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};

fn verify_signature(receipt: &Value, index: usize, source: &Value, output: usize) -> Result<()> {
    let tx = &receipt["tx"];
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(tx["inputs"][index]["previous_output"] == out_point(committed_transaction_hash(source)?, output as u64));
    ensure!(packed.raw().inputs().len() == packed.witnesses().len());
    let witness_args = packed::WitnessArgs::from_slice(&packed.witnesses().get(index).unwrap().raw_data())?;
    let bytes = witness_args.lock().to_opt().context("signature missing")?.raw_data();
    ensure!(bytes.len() == 65 && witness_args.as_slice() == witness(&bytes));
    let sig = RecoverableSignature::from_compact(&bytes[..64], RecoveryId::try_from(i32::from(bytes[64]))?)?;
    let placeholder = witness(&[0; 65]);
    let mut data = packed.calc_tx_hash().as_slice().to_vec();
    data.extend((placeholder.len() as u64).to_le_bytes());
    data.extend(placeholder);
    let digest = Message::from_digest(ckb_hash(&data));
    let public = Secp256k1::new().recover_ecdsa(&digest, &sig)?;
    let lock = &source["tx"]["outputs"][output]["lock"];
    ensure!(lock["args"] == hex0x(&ckb_hash(&public.serialize())[..20]));
    ensure!(lock["code_hash"] == "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649");
    Ok(())
}

#[test]
fn replay_saved_witnesses_and_dependency_hashes() -> Result<()> {
    check_receipts(serde_json::from_str(include_str!("../../docs/signed.json"))?, false)
}

#[test]
fn native_signatures() -> Result<()> {
    check_receipts(serde_json::from_str(include_str!("../../docs/native-signed.json"))?, true)
}

#[test]
#[ignore = "requires a local deployment"]
fn fresh_native() -> Result<()> {
    let dir = std::env::var("RUN_DIR")?;
    check_receipts(serde_json::from_slice(&fs::read(Path::new(&dir).join("native-signed.json"))?)?, true)
}

fn check_receipts(evidence: Value, current: bool) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    ensure!(evidence["revision"] == include_str!("../ckb.rev").trim());
    let mut profiles = vec![("original", "target/dex-lock", 7), ("cellscript", "target/artifacts/order.elf", 5)];
    if current {
        profiles.push(("native", "target/artifacts/native.elf", 5));
    }
    for (name, file, code) in profiles {
        let run = &evidence[name];
        let elf = fs::read(root.join(file))?;
        ensure!(run["sha256"] == sha256_hex(&elf) && run["data_hash"] == ckb_hash_hex(&elf));
        for step in ["deployment", "posted", "filled", "cancelled"] {
            let mut body = run[step]["tx"].clone();
            if step == "deployment" {
                ensure!(body["outputs_data"][0].is_null());
                body["outputs_data"][0] = json!(hex0x(&elf));
            }
            let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(body)?;
            let packed: packed::Transaction = rpc.into();
            ensure!(run[step]["tx_hash"] == hex0x(packed.calc_tx_hash().as_slice()));
            ensure!(run[step]["status"]["status"] == "committed");
        }
        for (stage, expected) in [("underpayment", code), ("unsigned_fill", -2), ("unsigned_cancel", -2)] {
            ensure!(run[stage]["matched_expected"] == true && run[stage]["expected"]["error_code"] == expected);
        }
        verify_signature(&run["posted"], 0, &run["deployment"], 1)?;
        verify_signature(&run["filled"], 1, &run["deployment"], 2)?;
        verify_signature(&run["cancelled"], 1, &run["posted"], 2)?;
        for (i, step) in ["filled", "cancelled"].iter().enumerate() {
            ensure!(run["posted"]["tx"]["outputs"][i]["lock"]["code_hash"] == run["data_hash"]);
            ensure!(
                run[*step]["tx"]["inputs"][0]["previous_output"]
                    == out_point(committed_transaction_hash(&run["posted"])?, i as u64)
            );
            ensure!(
                run[*step]["tx"]["cell_deps"][0]["out_point"] == out_point(committed_transaction_hash(&run["deployment"])?, 0)
            );
        }
        let owner = &run["posted"]["tx"]["outputs"][2]["lock"];
        ensure!(*owner == run["deployment"]["tx"]["outputs"][1]["lock"]);
        let maker: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(owner.clone())?.into();
        let order_args = if name == "native" {
            [maker.calc_script_hash().as_slice(), &[0], &(QUOTE as u128).to_le_bytes(), &[0; 32]].concat()
        } else {
            [maker.as_slice(), &[0], &(QUOTE as u128).to_be_bytes()].concat()
        };
        let order = json!({"code_hash":run["data_hash"],"hash_type":"data2","args":hex0x(&order_args)});
        ensure!(
            run["posted"]["tx"]["outputs"]
                == json!([output(PRINCIPAL, &order), output(PRINCIPAL, &order), output(PRINCIPAL, owner)])
        );
        if current {
            verify_signature(&json!({"tx":run["short_tx"]}), 1, &run["deployment"], 2)?;
            ensure!(run["short_tx"]["outputs"][0] == output(PRINCIPAL + QUOTE - 1, owner));
        }
        ensure!(run["filled"]["tx"]["outputs"][0] == output(PRINCIPAL + QUOTE, owner));
        ensure!(run["cancelled"]["tx"]["outputs"][0] == output(2 * PRINCIPAL, owner));
    }
    Ok(())
}

mod mixed;
mod tokens;
