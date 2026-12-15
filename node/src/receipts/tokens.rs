// SPDX-License-Identifier: MIT
use super::*;

fn signatures(rows: Value) -> Result<()> {
    ensure!(rows["revision"] == include_str!("../../ckb.rev").trim());
    for name in ["nervina", "translated", "standard"] {
        let r = &rows[name];
        let setup = &r["deployment"];
        let issued = &r["issued"];
        let orders = &r["posted"];
        let fill = &r["filled"];
        let transfer = &r["transferred"];
        verify_signature(issued, 0, setup, 5)?;
        verify_signature(orders, 0, setup, 3)?;
        verify_signature(orders, 1, setup, 4)?;
        verify_signature(fill, 2, issued, 0)?;
        verify_signature(transfer, 0, fill, 0)?;
        verify_signature(transfer, 1, fill, 1)?;
        let rejected = &r["rejected"];
        for control in ["short_old", "short_native", "wrong_old_unit", "wrong_native_unit", "excess_supply"] {
            verify_signature(&rejected[control], 2, issued, 0)?;
        }
        verify_signature(&rejected["missing_maker"], 0, fill, 0)?;
    }
    Ok(())
}

#[test]
fn both_currencies() -> Result<()> {
    signatures(serde_json::from_str(include_str!("../../../docs/tokens.json"))?)?;
    signatures(serde_json::from_str(include_str!("../../../docs/tokens-repeat.json"))?)
}

#[test]
#[ignore = "requires fresh node receipts"]
fn fresh() -> Result<()> {
    let path = Path::new(&std::env::var("RUN_DIR")?).join("tokens.json");
    signatures(serde_json::from_slice(&fs::read(path)?)?)
}
