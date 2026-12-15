//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{bytes::Bytes, packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

const PRINCIPAL: u64 = 500 * SHANNONS;
const QUOTE: u64 = 20 * SHANNONS;

fn user(secp_hash: &Value) -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":secp_hash,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

fn witness(signature: &[u8]) -> Vec<u8> {
    packed::WitnessArgs::new_builder().lock(Some(Bytes::copy_from_slice(signature)).pack()).build().as_slice().to_vec()
}

// Each signed transaction has one secp input in its group and no extra witnesses.
fn sign(tx: &mut Value, index: usize, key: &SecretKey) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    ensure!(rpc.inputs.len() == rpc.witnesses.len() && index < rpc.inputs.len());
    let packed: packed::Transaction = rpc.into();
    let empty = witness(&[0; 65]);
    let mut preimage = packed.calc_tx_hash().as_slice().to_vec();
    preimage.extend((empty.len() as u64).to_le_bytes());
    preimage.extend(empty);
    let message = Message::from_digest(ckb_hash(&preimage));
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
    let mut sig = bytes.to_vec();
    sig.push(i32::from(id) as u8);
    tx["witnesses"][index] = json!(hex0x(&witness(&sig)));
    Ok(())
}

fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn build(inputs: &[Value], outputs: Vec<Value>, deps: Vec<Value>) -> Result<Value> {
    let data = vec!["0x".into(); outputs.len()];
    transaction(inputs, outputs, data, deps, vec!["0x".into(); inputs.len()], vec![])
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            ensure!(status["transaction"]["witnesses"] == tx["witnesses"], "committed witnesses differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

fn order_lock(owner: &Value, hash: &str, native: bool) -> Result<Value> {
    let args: ckb_jsonrpc_types::Script = serde_json::from_value(owner.clone())?;
    let maker = packed::Script::from(args);
    let payload = if native {
        [maker.calc_script_hash().as_slice(), &[0], &(QUOTE as u128).to_le_bytes(), &[0; 32]].concat()
    } else {
        [maker.as_slice(), &[0], &(QUOTE as u128).to_be_bytes()].concat()
    };
    Ok(json!({"code_hash":hash,"hash_type":"data2","args":hex0x(&payload)}))
}

fn run(net: &mut CkbDevnet, genesis: &Value, file: &str, rejection: i64, native: bool) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let always = always_success_dep(base["hash"].as_str().context("genesis cellbase")?);
    let secp = ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp code")?)?);
    let secp_dep =
        json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("dep groups")?,0),"dep_type":"dep_group"});
    let (owner_key, owner) = user(&json!(&secp))?;
    let (buyer_key, buyer) = user(&json!(&secp))?;
    ensure!(owner != buyer);
    let code = fs::read(file)?;
    let hash = ckb_hash_hex(&code);
    let funding = net.collect_spendable((code.len() as u64 + 4000) * SHANNONS)?;
    let total = funding["total_capacity"].as_u64().context("total")?;
    let code_cap = (code.len() as u64 + 100) * SHANNONS;
    let buyer_cap = total - code_cap - PRINCIPAL * 3;
    let mut setup = build(
        funding_cells(&funding),
        vec![output(code_cap, &always_success_lock("0x")), output(PRINCIPAL * 3, &owner), output(buyer_cap, &buyer)],
        vec![always],
    )?;
    setup["outputs_data"][0] = json!(hex0x(&code));
    let mut deploy = commit(net, &setup, "fund and deploy")?;
    let code_dep = json!({"out_point":out_point(committed_transaction_hash(&deploy)?,0),"dep_type":"code"});
    let order = order_lock(&owner, &hash, native)?;
    let mut post = build(
        &[input(&deploy, 1)],
        vec![output(PRINCIPAL, &order), output(PRINCIPAL, &order), output(PRINCIPAL, &owner)],
        vec![secp_dep.clone()],
    )?;
    sign(&mut post, 0, &owner_key)?;
    let posted = commit(net, &post, "maker posts two orders")?;
    let payment = |paid: u64| {
        build(
            &[input(&posted, 0), input(&deploy, 2)],
            vec![output(PRINCIPAL + paid, &owner), output(buyer_cap - paid, &buyer)],
            vec![code_dep.clone(), secp_dep.clone()],
        )
    };
    let mut short = payment(QUOTE - 1)?;
    sign(&mut short, 1, &buyer_key)?;
    let underpayment = net.dry_run_rejects(&short, "underpayment", Some("Inputs[0].Lock"), Some(&hash), Some(rejection))?;
    let mut fill = payment(QUOTE)?;
    let unsigned = net.dry_run_rejects(&fill, "missing buyer signature", Some("Inputs[1].Lock"), Some(&secp), Some(-2))?;
    sign(&mut fill, 1, &buyer_key)?;
    let filled = commit(net, &fill, "buyer pays exact price")?;
    let mut cancel = build(&[input(&posted, 1), input(&posted, 2)], vec![output(PRINCIPAL * 2, &owner)], vec![code_dep, secp_dep])?;
    let no_owner = net.dry_run_rejects(&cancel, "missing owner signature", Some("Inputs[1].Lock"), Some(&secp), Some(-2))?;
    sign(&mut cancel, 1, &owner_key)?;
    let cancelled = commit(net, &cancel, "owner cancels")?;
    // Keep the dependencies reproducible without republishing upstream binaries.
    deploy["tx"]["outputs_data"][0] = Value::Null;
    Ok(
        json!({"elf":file,"sha256":sha256_hex(&code),"data_hash":hash,"deployment":deploy,"posted":posted,"filled":filled,"cancelled":cancelled,
        "underpayment":underpayment,"unsigned_fill":unsigned,"unsigned_cancel":no_owner,"short_tx":short}),
    )
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = Command::new(&binary).arg("--version").output()?;
    let version = String::from_utf8(version.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "unexpected CKB version {version}");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let reference = run(&mut net, &genesis, "target/dex-lock", 7, false)?;
    let translated = run(&mut net, &genesis, "target/artifacts/order.elf", 7, false)?;
    let native = run(&mut net, &genesis, "target/artifacts/native.elf", 5, true)?;
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"original":reference,"cellscript":translated,"native":native});
    fs::write(dir.join("native-signed.json"), serde_json::to_string_pretty(&report)?)?;
    let mut paired = mixed::run(&mut net, &genesis)?;
    for name in ["ckb", "revision", "binary_sha256", "genesis"] {
        paired[name] = report[name].clone();
    }
    fs::write(dir.join("mixed-signed.json"), serde_json::to_string_pretty(&paired)?)?;
    let mut tokens = json!({
        "nervina":tokens::run(&mut net,&genesis,"target/sudt",13)?,
        "translated":tokens::run(&mut net,&genesis,"target/artifacts/sudt.elf",13)?,
        "standard":tokens::run(&mut net,&genesis,".deps/ckb-sdk-rust/src/test-data/simple_udt",-52)?
    });
    for name in ["ckb", "revision", "binary_sha256", "genesis"] {
        tokens[name] = report[name].clone();
    }
    fs::write(dir.join("tokens.json"), serde_json::to_string_pretty(&tokens)?)?;
    Ok(())
}

mod mixed;
#[cfg(test)]
mod receipts;
mod tokens;
