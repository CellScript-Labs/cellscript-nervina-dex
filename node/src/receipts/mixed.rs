// SPDX-License-Identifier: MIT
use super::*;

fn check(report: Value) -> Result<()> {
    ensure!(report["revision"] == include_str!("../../ckb.rev").trim());
    let setup = &report["deployment"];
    let old = &report["legacy"];
    let new = &report["posted"];
    let fill = &report["filled"];
    let renew = &report["renewed"];
    let settle = &report["settled"];
    let bad = &report["rejected"];
    for (receipt, index, source, output) in [
        (old, 0, setup, 2),
        (new, 0, setup, 3),
        (fill, 2, setup, 4),
        (renew, 1, old, 2),
        (settle, 1, fill, 2),
        (&bad["old_short"], 2, setup, 4),
        (&bad["native_short"], 2, setup, 4),
        (&bad["swapped"], 2, setup, 4),
        (&bad["no_maker"], 1, fill, 2),
        (&bad["renewed_short"], 1, fill, 2),
    ] {
        verify_signature(receipt, index, source, output)?;
        for i in 0..index {
            ensure!(receipt["tx"]["witnesses"][i] == "0x");
        }
    }
    // The old order permits Alice to cancel. Only the application and her
    // signature bind the exact new terms at the instant of re-posting.
    let maker: ckb_jsonrpc_types::Script = serde_json::from_value(setup["tx"]["outputs"][2]["lock"].clone())?;
    let expected = packed::Script::from(maker);
    let prev = decode_hex(old["tx"]["outputs"][1]["lock"]["args"].as_str().context("old terms")?)?;
    let next = decode_hex(renew["tx"]["outputs"][0]["lock"]["args"].as_str().context("new terms")?)?;
    ensure!(prev.len() == expected.as_slice().len() + 17 && next.len() == 81);
    let (encoded, terms) = prev.split_at(expected.as_slice().len());
    ensure!(encoded == expected.as_slice());
    ensure!(&next[..32] == expected.calc_script_hash().as_slice());
    ensure!(terms[0] == 0 && next[32] == terms[0] && next[49..] == [0; 32]);
    let quote = u128::from_be_bytes(terms[1..].try_into()?);
    ensure!(quote == QUOTE as u128 && u128::from_le_bytes(next[33..49].try_into()?) == quote);
    Ok(())
}

#[test]
fn signed_orders() -> Result<()> {
    check(serde_json::from_str(include_str!("../../../docs/mixed-signed.json"))?)?;
    check(serde_json::from_str(include_str!("../../../docs/mixed-alternate.json"))?)
}

#[test]
#[ignore = "requires a fresh mixed deployment"]
fn fresh() -> Result<()> {
    let path = Path::new(&std::env::var("RUN_DIR")?).join("mixed-signed.json");
    check(serde_json::from_slice(&fs::read(path)?)?)
}

#[test]
fn maker_checks_the_entire_unsigned_renewal() -> Result<()> {
    let rows: Value = serde_json::from_str(include_str!("../../../docs/mixed-signed.json"))?;
    let posted = &rows["legacy"];
    let maker = &rows["deployment"]["tx"]["outputs"][2]["lock"];
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().context("repository root")?;
    let old = ckb_hash_hex(&fs::read(root.join("target/dex-lock"))?);
    let new = ckb_hash_hex(&fs::read(root.join("target/artifacts/native.elf"))?);
    let unsigned = &rows["rejected"]["unsigned_maker"]["tx"];
    let deps = unsigned["cell_deps"].as_array().context("deps")?;
    let review = |proposal: &Value| crate::mixed::review_renewal(proposal, posted, maker, &old, &new, deps);
    review(unsigned)?;
    for offset in [0, 32, 33, 49] {
        let mut proposal = unsigned.clone();
        let args = &mut proposal["outputs"][0]["lock"]["args"];
        let mut raw = decode_hex(args.as_str().context("args")?)?;
        raw[offset] ^= 1;
        *args = json!(hex0x(&raw));
        ensure!(review(&proposal).is_err());
    }
    for (path, value) in [
        ("/inputs/0/previous_output/index", json!("0x0")),
        ("/cell_deps/0/dep_type", json!("dep_group")),
        ("/outputs/0/lock/code_hash", json!(old)),
        ("/outputs/0/capacity", json!(format!("0x{:x}", PRINCIPAL - 1))),
        ("/outputs/1/lock/args", rows["deployment"]["tx"]["outputs"][3]["lock"]["args"].clone()),
        ("/outputs_data/1", json!("0x01")),
        ("/witnesses/0", json!("0x01")),
    ] {
        let mut proposal = unsigned.clone();
        *proposal.pointer_mut(path).context("field")? = value;
        ensure!(review(&proposal).is_err());
    }
    Ok(())
}
