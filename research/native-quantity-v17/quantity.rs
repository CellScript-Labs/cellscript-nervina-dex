// SPDX-License-Identifier: MIT
#[test]
fn quote_storage() {
    let dir = std::path::PathBuf::from(std::env::var("NATIVE_IMAGES").unwrap());
    let mut results = json!({});
    for shape in ["original", "flat", "tagged"] {
        let file = dir.join(format!("{shape}.elf"));
        let elf = std::fs::read(&file).unwrap();
        let mut rows = vec![];
        for spec in fixtures() {
            if matches!(spec.change, Variation::InvalidOwner | Variation::ShortPrice | Variation::ShortUnit | Variation::TrailingArgs)
            {
                continue;
            }
            rows.push(json!([spec.name, execute(&elf, spec, Encoding::Native)]));
        }
        assert_eq!(rows.len(), 25);
        for (name, encoding) in [
            ("empty", Encoding::Truncated(0)),
            ("short owner", Encoding::Truncated(31)),
            ("short quote", Encoding::Truncated(48)),
            ("short unit", Encoding::Truncated(80)),
            ("trailing field", Encoding::Trailing),
            ("unexpected unit", Encoding::UnexpectedUnit),
        ] {
            rows.push(json!([name, execute(&elf, order(name, 1, Variation::Normal), encoding)]));
        }
        for (name, quote, tokens, exit) in [
            ("high word below", 1u128 << 127, (1u128 << 127) - 1, 1),
            ("high word above", (1u128 << 127) - 1, 1u128 << 127, 0),
            ("maximum", u128::MAX, u128::MAX, 0),
            ("zero", 0, 0, 0),
        ] {
            let spec = Order { setup: 2, quote, tokens, ..order(name, exit, Variation::Normal) };
            rows.push(json!([name, execute(&elf, spec, Encoding::Native)]));
        }
        results[shape] = json!(rows);
        std::fs::copy(file, "target/artifacts/native.elf").unwrap();
        native_owner_comparison_cost();
    }
    std::fs::write(dir.join("observed.json"), serde_json::to_string_pretty(&results).unwrap()).unwrap();
    for shape in ["flat", "tagged"] {
        for (a, b) in results["original"].as_array().unwrap().iter().zip(results[shape].as_array().unwrap()) {
            assert_eq!(a[0], b[0]);
            for key in ["exit", "tx_bytes", "script_hash", "packed", "inputs", "syscalls"] {
                assert_eq!(a[1][key], b[1][key], "{} {shape} {key}", a[0]);
            }
        }
    }
}
fn coordinate(domain: u8, index: u32) -> packed::OutPoint {
    packed::OutPoint::new_builder().tx_hash([domain; 32].pack()).index(index).build()
}

fn fixed_program(ctx: &mut Context, elf: &[u8]) -> packed::OutPoint {
    let point = coordinate(0x50, 0);
    let identity = packed::Script::new_builder().code_hash([0x49; 32].pack()).build();
    let output = packed::CellOutput::new_builder().type_(Some(identity).pack()).capacity(200_000 * 100_000_000u64).build();
    ctx.create_cell_with_out_point(point.clone(), output, Bytes::copy_from_slice(elf));
    point
}
