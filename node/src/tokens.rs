// SPDX-License-Identifier: MIT
//! Exercise an upstream sUDT issued before either order exists.
use super::*;

const PRICE: u128 = (1 << 72) + 19;
const REST: u128 = 12345;
const SUPPLY: u128 = PRICE * 2 + REST;
const PAYOUT: u64 = 200 * SHANNONS;

fn script(value: &Value) -> Result<packed::Script> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Script>(value.clone())?.into())
}

fn coins(capacity: u64, owner: &Value, currency: &Value) -> Value {
    let mut cell = output(capacity, owner);
    cell["type"] = currency.clone();
    cell
}

fn amount(units: u128) -> Value {
    json!(hex0x(&units.to_le_bytes()))
}

pub(super) fn run(net: &mut CkbDevnet, genesis: &Value, currency_path: &str, excess_exit: i64) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let secp_code = decode_hex(base["outputs_data"][1].as_str().context("secp")?)?;
    let secp = ckb_hash_hex(&secp_code);
    let wallet =
        json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("group")?,0),"dep_type":"dep_group"});
    let (issuer_key, issuer) = user(&json!(secp))?;
    let (a_key, a) = user(&json!(secp))?;
    let (b_key, b) = user(&json!(secp))?;
    let (buyer_key, buyer) = user(&json!(secp))?;
    ensure!(issuer != a && issuer != b && issuer != buyer && a != b && a != buyer && b != buyer);
    let old = fs::read("target/dex-lock")?;
    let new = fs::read("target/artifacts/native.elf")?;
    let token = fs::read(currency_path)?;
    let currency = json!({"code_hash":ckb_hash_hex(&token),"hash_type":"data2","args":hex0x(script(&issuer)?.calc_script_hash().as_slice())});
    let unit = script(&currency)?.calc_script_hash();
    let mut outputs = Vec::new();
    let mut elf_capacity = 0;
    for code in [&old, &new, &token] {
        let budget = (code.len() as u64 + 100) * SHANNONS;
        outputs.push(output(budget, &always_success_lock("0x")));
        elf_capacity += budget;
    }
    let funding = net.collect_spendable(elf_capacity + 4 * PRINCIPAL)?;
    let remaining = funding["total_capacity"].as_u64().context("capacity")? - elf_capacity - 2 * PRINCIPAL;
    outputs.extend([output(PRINCIPAL, &a), output(PRINCIPAL, &b), output(remaining, &issuer)]);
    let mut setup =
        build(funding_cells(&funding), outputs, vec![always_success_dep(base["hash"].as_str().context("cellbase")?)])?;
    for (i, code) in [&old, &new, &token].into_iter().enumerate() {
        setup["outputs_data"][i] = json!(hex0x(code));
    }
    let mut deployed = commit(net, &setup, "deploy old and new orders plus upstream currency")?;
    let id = committed_transaction_hash(&deployed)?;
    let dep = |i| json!({"out_point":out_point(id,i),"dep_type":"code"});
    let mut mint = build(
        &[input(&deployed, 5)],
        vec![coins(PRINCIPAL, &buyer, &currency), output(remaining - PRINCIPAL, &issuer)],
        vec![dep(2), wallet.clone()],
    )?;
    mint["outputs_data"][0] = amount(SUPPLY);
    sign(&mut mint, 0, &issuer_key)?;
    let issued = commit(net, &mint, "issuer creates buyer tokens")?;

    let mut posted = build(
        &[input(&deployed, 3), input(&deployed, 4)],
        vec![
            output(
                PRINCIPAL,
                &json!({"code_hash":ckb_hash_hex(&old),"hash_type":"data2","args":hex0x(&[script(&a)?.as_slice(),&[2],&PRICE.to_be_bytes(),unit.as_slice()].concat())}),
            ),
            output(
                PRINCIPAL,
                &json!({"code_hash":ckb_hash_hex(&new),"hash_type":"data2","args":hex0x(&[script(&b)?.calc_script_hash().as_slice(),&[2],&PRICE.to_le_bytes(),unit.as_slice()].concat())}),
            ),
        ],
        vec![wallet.clone()],
    )?;
    sign(&mut posted, 0, &a_key)?;
    sign(&mut posted, 1, &b_key)?;
    let orders = commit(net, &posted, "two makers post orders priced in the same existing token")?;

    let mut exchange = build(
        &[input(&orders, 0), input(&orders, 1), input(&issued, 0)],
        vec![coins(PAYOUT, &a, &currency), coins(PAYOUT, &b, &currency), coins(PRINCIPAL * 3 - 2 * PAYOUT, &buyer, &currency)],
        vec![dep(0), dep(1), dep(2), wallet.clone()],
    )?;
    exchange["outputs_data"] = json!([amount(PRICE), amount(PRICE), amount(REST)]);
    let mut rejected = json!({});
    for (case, location, code, exit) in [
        ("short_old", "Inputs[0].Lock", &old, 12),
        ("short_native", "Inputs[1].Lock", &new, 5),
        ("wrong_old_unit", "Inputs[0].Lock", &old, 11),
        ("wrong_native_unit", "Inputs[1].Lock", &new, 5),
        ("excess_supply", "Inputs[2].Type", &token, excess_exit),
        ("missing_buyer", "Inputs[2].Lock", &secp_code, -2),
    ] {
        let mut alternative = exchange.clone();
        match case {
            "short_old" | "short_native" => {
                alternative["outputs_data"][usize::from(case == "short_native")] = amount(PRICE - 1);
                alternative["outputs_data"][2] = amount(REST + 1);
            }
            "wrong_old_unit" | "wrong_native_unit" => {
                alternative["outputs"][usize::from(case == "wrong_native_unit")]["type"]["args"] =
                    json!(hex0x(script(&buyer)?.calc_script_hash().as_slice()));
            }
            "excess_supply" => alternative["outputs_data"][2] = amount(REST + 1),
            "missing_buyer" => {}
            _ => unreachable!(),
        }
        if case != "missing_buyer" {
            sign(&mut alternative, 2, &buyer_key)?;
        }
        let result = net.dry_run_rejects(&alternative, case, Some(location), Some(&ckb_hash_hex(code)), Some(exit))?;
        rejected[case] = json!({"tx":alternative,"result":result});
    }
    sign(&mut exchange, 2, &buyer_key)?;
    let fill = commit(net, &exchange, "exchange old and native orders for conserved tokens")?;
    let mut transfer = build(
        &[input(&fill, 0), input(&fill, 1)],
        vec![coins(PAYOUT, &a, &currency), coins(PAYOUT, &b, &currency)],
        vec![dep(2), wallet],
    )?;
    transfer["outputs_data"] = json!([amount(PRICE - 1), amount(PRICE + 1)]);
    sign(&mut transfer, 0, &a_key)?;
    let missing = net.dry_run_rejects(&transfer, "missing second maker", Some("Inputs[1].Lock"), Some(&secp), Some(-2))?;
    rejected["missing_maker"] = json!({"tx":transfer,"result":missing});
    sign(&mut transfer, 1, &b_key)?;
    let transferred = commit(net, &transfer, "makers spend both token outputs")?;
    for i in 0..3 {
        deployed["tx"]["outputs_data"][i] = Value::Null;
    }
    Ok(
        json!({"sha256":[sha256_hex(&old),sha256_hex(&new),sha256_hex(&token)],"deployment":deployed,"issued":issued,"posted":orders,"filled":fill,"transferred":transferred,"rejected":rejected}),
    )
}
