// SPDX-License-Identifier: MIT
//! Two already posted orders with different makers and independent deployment identities.
use super::*;

fn deny(net: &mut CkbDevnet, body: &Value, label: &str, slot: usize, hash: &str, code: i64) -> Result<Value> {
    let reason = net.dry_run_rejects(body, label, Some(&format!("Inputs[{slot}].Lock")), Some(hash), Some(code))?;
    Ok(json!({"tx":body,"result":reason}))
}

// Check this exact zero-fee, setup-0 handover against the maker and trusted deployments.
// This application requirement is stronger than the old order's cancellation path.
pub(super) fn review_renewal(
    proposal: &Value,
    posted: &Value,
    maker: &Value,
    original_code: &str,
    replacement_code: &str,
    deps: &[Value],
) -> Result<()> {
    let previous = &posted["tx"]["outputs"][1];
    let terms = &previous["lock"];
    ensure!(terms["hash_type"] == "data2" && terms["code_hash"] == original_code);
    ensure!(previous == &output(PRINCIPAL, terms));
    ensure!(posted["tx"]["outputs"][2] == output(PRINCIPAL, maker));
    let owner: ckb_jsonrpc_types::Script = serde_json::from_value(maker.clone())?;
    let full = packed::Script::from(owner);
    let bytes = decode_hex(terms["args"].as_str().context("previous arguments")?)?;
    let rest = bytes.strip_prefix(full.as_slice()).context("wrong maker")?;
    ensure!(rest.len() == 17 && rest[0] == 0);
    let amount = u128::from_be_bytes(rest[1..].try_into()?);
    ensure!(amount == QUOTE as u128);
    let mut next = full.calc_script_hash().as_slice().to_vec();
    next.push(0);
    next.extend(amount.to_le_bytes());
    next.extend([0; 32]);
    let script = json!({"hash_type":"data2","code_hash":replacement_code,"args":hex0x(&next)});
    let expected =
        build(&[input(posted, 1), input(posted, 2)], vec![output(PRINCIPAL, &script), output(PRINCIPAL, maker)], deps.to_vec())?;
    ensure!(*proposal == expected, "renewal must preserve the order, deployment, maker change and exact spend");
    Ok(())
}

pub(super) fn run(net: &mut CkbDevnet, genesis: &Value) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let secp = ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp")?)?);
    let wallet =
        json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("group")?,0),"dep_type":"dep_group"});
    let (alice_key, alice) = user(&json!(&secp))?;
    let (bob_key, bob) = user(&json!(&secp))?;
    let (taker_key, taker) = user(&json!(&secp))?;
    ensure!(alice != bob && alice != taker && bob != taker);
    let old = fs::read("target/dex-lock")?;
    let native = fs::read("target/artifacts/native.elf")?;
    let legacy_hash = ckb_hash_hex(&old);
    let native_hash = ckb_hash_hex(&native);
    ensure!(legacy_hash != native_hash);
    let legacy_cap = (old.len() as u64 + 100) * SHANNONS;
    let native_cap = (native.len() as u64 + 100) * SHANNONS;
    let funding = net.collect_spendable(legacy_cap + native_cap + 7 * PRINCIPAL)?;
    let buyer_cap = funding["total_capacity"].as_u64().context("capacity")? - legacy_cap - native_cap - 5 * PRINCIPAL;
    let mut setup = build(
        funding_cells(&funding),
        vec![
            output(legacy_cap, &always_success_lock("0x")),
            output(native_cap, &always_success_lock("0x")),
            output(3 * PRINCIPAL, &alice),
            output(2 * PRINCIPAL, &bob),
            output(buyer_cap, &taker),
        ],
        vec![always_success_dep(base["hash"].as_str().context("cellbase")?)],
    )?;
    setup["outputs_data"][0] = json!(hex0x(&old));
    setup["outputs_data"][1] = json!(hex0x(&native));
    let mut deployment = commit(net, &setup, "deploy both order programs")?;
    let id = committed_transaction_hash(&deployment)?;
    let dep = |i| json!({"out_point":out_point(id,i),"dep_type":"code"});
    let old_order = order_lock(&alice, &legacy_hash, false)?;
    let new_order = order_lock(&bob, &native_hash, true)?;
    let mut a = build(
        &[input(&deployment, 2)],
        vec![output(PRINCIPAL, &old_order), output(PRINCIPAL, &old_order), output(PRINCIPAL, &alice)],
        vec![wallet.clone()],
    )?;
    sign(&mut a, 0, &alice_key)?;
    let legacy = commit(net, &a, "Alice posts two original Rust orders")?;
    let mut b =
        build(&[input(&deployment, 3)], vec![output(PRINCIPAL, &new_order), output(PRINCIPAL, &bob)], vec![wallet.clone()])?;
    sign(&mut b, 0, &bob_key)?;
    let posted = commit(net, &b, "Bob posts a native order")?;

    let amount = PRINCIPAL + QUOTE;
    let change = buyer_cap - 2 * QUOTE;
    let pair = |left, right| {
        build(
            &[input(&legacy, 0), input(&posted, 0), input(&deployment, 4)],
            vec![output(left, &alice), output(right, &bob), output(change + 2 * amount - left - right, &taker)],
            vec![dep(0), dep(1), wallet.clone()],
        )
    };
    let mut rejected = json!({});
    // Swapping recipients violates both Locks. The pinned node visits Lock groups by Script hash.
    let script_id = |lock: &Value| -> Result<packed::Byte32> {
        let script: ckb_jsonrpc_types::Script = serde_json::from_value(lock.clone())?;
        Ok(packed::Script::from(script).calc_script_hash())
    };
    let first = if script_id(&old_order)? < script_id(&new_order)? {
        ("swapped", 0, &legacy_hash, 6)
    } else {
        ("swapped", 1, &native_hash, 5)
    };
    for (name, slot, hash, code) in [("old_short", 0, &legacy_hash, 7), ("native_short", 1, &native_hash, 5), first] {
        let mut proposal = pair(amount - u64::from(name == "old_short"), amount - u64::from(name == "native_short"))?;
        if name == "swapped" {
            proposal["outputs"].as_array_mut().context("outputs")?.swap(0, 1);
        }
        sign(&mut proposal, 2, &taker_key)?;
        rejected[name] = deny(net, &proposal, name, slot, hash, code)?;
    }
    let mut fill = pair(amount, amount)?;
    rejected["no_buyer"] = deny(net, &fill, "unsigned joint fill", 2, &secp, -2)?;
    sign(&mut fill, 2, &taker_key)?;
    let filled = commit(net, &fill, "one taker settles both orders")?;

    // Cancellation requires an input under Alice's Lock. She signs the replacement terms.
    let replacement = order_lock(&alice, &native_hash, true)?;
    let renew = |source, remaining, owner| {
        build(
            &[input(&legacy, 1), source],
            vec![output(PRINCIPAL, &replacement), output(remaining, owner)],
            vec![dep(0), wallet.clone()],
        )
    };
    let mut wrong = renew(input(&filled, 2), change, &taker)?;
    sign(&mut wrong, 1, &taker_key)?;
    rejected["no_maker"] = deny(net, &wrong, "taker cannot migrate", 0, &legacy_hash, 6)?;
    let mut renewal = renew(input(&legacy, 2), PRINCIPAL, &alice)?;
    rejected["unsigned_maker"] = deny(net, &renewal, "unsigned renewal", 1, &secp, -2)?;
    review_renewal(&renewal, &legacy, &alice, &legacy_hash, &native_hash, &[dep(0), wallet.clone()])?;
    sign(&mut renewal, 1, &alice_key)?;
    let renewed = commit(net, &renewal, "cancel original and post native in one transaction")?;

    let settle = |paid| {
        build(
            &[input(&renewed, 0), input(&filled, 2)],
            vec![output(PRINCIPAL + paid, &alice), output(change - paid, &taker)],
            vec![dep(1), wallet.clone()],
        )
    };
    let mut short = settle(QUOTE - 1)?;
    sign(&mut short, 1, &taker_key)?;
    rejected["renewed_short"] = deny(net, &short, "renewed short", 0, &native_hash, 5)?;
    let mut payment = settle(QUOTE)?;
    sign(&mut payment, 1, &taker_key)?;
    let settled = commit(net, &payment, "buyer spends the native successor")?;
    deployment["tx"]["outputs_data"][0] = Value::Null;
    deployment["tx"]["outputs_data"][1] = Value::Null;
    Ok(json!({
        "sha256":[sha256_hex(&old),sha256_hex(&native)],"deployment":deployment,"legacy":legacy,"posted":posted,
        "filled":filled,"renewed":renewed,"settled":settled,"rejected":rejected
    }))
}
