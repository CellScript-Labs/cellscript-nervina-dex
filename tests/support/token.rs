// SPDX-License-Identifier: MIT
use super::*;
use ckb_testtool::ckb_types::core::ScriptHashType;

fn execute(elf: &[u8], args_size: usize, inputs: &[Vec<u8>], outputs: &[Vec<u8>], expected: i8) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let helper = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let lock = ctx.build_script_with_hash_type(&helper, ScriptHashType::Data2, Bytes::from_static(b"owner")).unwrap();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let mut args = lock.calc_script_hash().as_slice().to_vec();
    args.resize(args_size, 0);
    let asset = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, args.into()).unwrap();
    let plain = packed::CellOutput::new_builder().capacity(1_000_000_000_000u64).lock(lock).build();
    let token = plain.clone().as_builder().type_(Some(asset.clone()).pack()).capacity(50_000_000_000u64).build();
    let mut builder = TransactionBuilder::default();
    for (cell, data) in inputs.iter().map(|v| (token.clone(), v.clone())).chain([(plain.clone(), vec![0; 3])]) {
        let op = ctx.create_cell(cell, data.into());
        builder = builder.input(packed::CellInput::new_builder().previous_output(op).build());
    }
    for data in outputs {
        builder = builder.output(token.clone()).output_data(Bytes::from(data.clone()).pack());
    }
    let other = plain.as_builder().capacity(10_000_000_000u64).build();
    let tx = ctx.complete_tx(builder.output(other).output_data(Bytes::new().pack()).build());
    let row = observe(&ctx, &tx, &asset, ScriptGroupType::Type, elf, expected == 0);
    assert_eq!(row["exit"], expected);
    row
}

#[test]
fn token_group() {
    let rust = std::fs::read("target/sudt").unwrap();
    let program = cellscript::compile_file_with_entry_action(
        "src/sudt.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "verify",
    )
    .unwrap();
    let elf = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let amount = |n: u128| n.to_le_bytes().to_vec();
    let max = u128::MAX;
    let mut rows = vec![];
    for (name, args, inputs, outputs, expected) in [
        ("owner issues", 32, vec![], vec![amount(max)], 0),
        ("owner skips data checks", 32, vec![vec![]], vec![vec![0; 19]], 0),
        ("split across limbs", 0, vec![amount(1 << 64)], vec![amount(u64::MAX.into()), amount(1)], 0),
        ("burn", 31, vec![amount(max)], vec![], 0),
        ("empty mint", 33, vec![], vec![amount(0)], 0),
        ("supply increases", 33, vec![amount(4)], vec![amount(5)], 13),
        ("unauthorized mint", 31, vec![], vec![amount(1)], 13),
        ("short input", 0, vec![vec![0; 15]], vec![], 12),
        ("long output", 0, vec![amount(1)], vec![vec![0; 17]], -1),
        ("input overflow", 0, vec![amount(max), amount(1)], vec![], -1),
        ("output overflow", 0, vec![amount(max)], vec![amount(max), amount(1)], -1),
        ("input size before sum", 0, vec![amount(max), amount(1), vec![]], vec![], 12),
        ("input sum before output size", 0, vec![amount(max), amount(1)], vec![vec![]], -1),
        ("output size before sum", 0, vec![amount(max)], vec![amount(max), amount(1), vec![]], 12),
    ] {
        eprintln!("case {name}");
        let upstream = execute(&rust, args, &inputs, &outputs, expected);
        let translated = execute(elf, args, &inputs, &outputs, expected);
        assert_eq!(upstream["tx_bytes"], translated["tx_bytes"]);
        rows.push(json!({"name":name, "upstream":upstream, "cellscript":translated}));
    }
    std::fs::write("target/sudt.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(std::fs::read("target/sudt.json").unwrap(), include_bytes!("../../docs/sudt.json"));
}
