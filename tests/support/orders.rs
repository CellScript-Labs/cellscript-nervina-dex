use super::*;

const PRINCIPAL: u64 = 50_000_000_000;
const PRICE: u128 = 0x10203;
const WIDE: u128 = (1 << 112) + PRICE;

#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
enum Variation {
    #[default]
    Normal,
    OwnerCancel,
    OwnerAfter,
    WrongReceiver,
    WrongUnit,
    MissingUnit,
    ShortUnit,
    ShortPrice,
    InvalidOwner,
    TrailingArgs,
    Shifted,
    WrongPosition,
    TwoOrders,
    NoPosition,
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
struct Order {
    name: &'static str,
    setup: u8,
    #[serde(serialize_with = "decimal")]
    quote: u128,
    capacity: u64,
    #[serde(serialize_with = "decimal")]
    tokens: u128,
    owner_args_len: usize,
    change: Variation,
    expected_rust_exit: i8,
}

fn order(name: &'static str, exit: i8, change: Variation) -> Order {
    Order {
        name,
        setup: 0,
        quote: PRICE,
        capacity: PRINCIPAL + PRICE as u64,
        tokens: PRICE,
        owner_args_len: 20,
        change,
        expected_rust_exit: exit,
    }
}

fn fixtures() -> Vec<Order> {
    use Variation::*;
    let exact = PRINCIPAL + PRICE as u64;
    vec![
        order("fungible exact", 0, Normal),
        Order { capacity: exact - 1, ..order("fungible one short", 7, Normal) },
        Order { capacity: exact + 1, ..order("fungible excess", 0, Normal) },
        Order { quote: 0, capacity: PRINCIPAL - 1, ..order("principal missing", 7, Normal) },
        Order { quote: u128::MAX, ..order("price plus principal overflows", 10, Normal) },
        Order { setup: 4, quote: PRINCIPAL as u128, capacity: PRINCIPAL, ..order("NFT exact", 0, Normal) },
        Order { setup: 4, quote: PRINCIPAL as u128, capacity: PRINCIPAL - 1, ..order("NFT one short", 8, Normal) },
        Order { setup: 4, quote: WIDE, ..order("wide NFT quote", 8, Normal) },
        Order { setup: 2, quote: WIDE, tokens: WIDE, ..order("token exact wide", 0, Normal) },
        Order { setup: 2, quote: WIDE, tokens: WIDE - 1, ..order("token one short", 12, Normal) },
        Order { setup: 6, tokens: PRICE + 1, ..order("token NFT excess", 0, Normal) },
        Order { setup: 2, ..order("wrong unit", 11, WrongUnit) },
        Order { setup: 6, ..order("no unit", 11, MissingUnit) },
        Order { setup: 2, ..order("unit hash truncated", 5, ShortUnit) },
        Order { setup: 1, ..order("receiver bit", 9, Normal) },
        Order { setup: 8, ..order("reserved bit", 9, Normal) },
        order("price truncated", 5, ShortPrice),
        order("owner encoding", 4, InvalidOwner),
        order("recipient differs", 6, WrongReceiver),
        order("trailing args ignored", 0, TrailingArgs),
        Order { owner_args_len: 0, ..order("empty owner arguments", 0, Normal) },
        Order { owner_args_len: 97, ..order("long owner arguments", 0, Normal) },
        Order { quote: u128::MAX, ..order("owner before order", 0, OwnerCancel) },
        Order { quote: u128::MAX, ..order("owner after order", 0, OwnerAfter) },
        Order { setup: 1, ..order("bad setup before cancellation", 9, OwnerCancel) },
        order("index one", 0, Shifted),
        order("payment at wrong index", 6, WrongPosition),
        order("no output at selected index", 1, NoPosition),
        order("same Lock twice uses first position", 0, TwoOrders),
    ]
}

enum Encoding {
    Original,
    Native,
    Truncated(usize),
    Trailing,
    UnexpectedUnit,
}

fn run(elf: &[u8], case: Order) -> Value {
    execute(elf, case, Encoding::Original)
}

fn execute(elf: &[u8], case: Order, encoding: Encoding) -> Value {
    execute_with_decoy(elf, case, encoding, vec![0x32; case.owner_args_len])
}

fn execute_with_decoy(elf: &[u8], case: Order, encoding: Encoding, decoy_args: Vec<u8>) -> Value {
    use Variation::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let owner = ctx.build_script(&aux, vec![0x31; case.owner_args_len].into()).unwrap();
    let decoy = ctx.build_script(&aux, decoy_args.into()).unwrap();
    let unit = ctx.build_script(&aux, Bytes::from_static(b"unit")).unwrap();
    let other_unit = ctx.build_script(&aux, Bytes::from_static(b"other-unit")).unwrap();
    let mut native = owner.calc_script_hash().as_slice().to_vec();
    native.push(case.setup);
    native.extend(case.quote.to_le_bytes());
    native.extend(if case.setup & 2 == 0 { [0; 32] } else { unit.calc_script_hash().as_slice().try_into().unwrap() });
    assert_eq!(native.len(), 81);
    let mut args = owner.as_slice().to_vec();
    args.push(case.setup);
    args.extend(case.quote.to_be_bytes());
    let mut ty = None;
    let mut data = Bytes::new();
    if case.setup & 2 != 0 {
        args.extend(unit.calc_script_hash().as_slice());
        ty = match case.change {
            WrongUnit => Some(other_unit),
            MissingUnit => None,
            _ => Some(unit),
        };
        data = Bytes::copy_from_slice(&case.tokens.to_le_bytes());
    }
    match case.change {
        ShortUnit | ShortPrice => {
            args.pop();
        }
        InvalidOwner => args[4] = 17,
        TrailingArgs => args.extend([0xf0, 0xee]),
        _ => {}
    }
    let args = match encoding {
        Encoding::Original => args,
        Encoding::Native => native,
        Encoding::Truncated(n) => native[..n].to_vec(),
        Encoding::Trailing => {
            native.push(1);
            native
        }
        Encoding::UnexpectedUnit => {
            native[80] = 1;
            native
        }
    };
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let dex = ctx.build_script(&code, Bytes::from(args)).unwrap();
    let inputs = match case.change {
        OwnerCancel => vec![owner.clone(), dex.clone()],
        OwnerAfter => vec![dex.clone(), owner.clone()],
        TwoOrders => vec![dex.clone(), dex.clone()],
        Shifted | WrongPosition | NoPosition => vec![decoy.clone(), dex.clone()],
        _ => vec![dex.clone()],
    };
    let outputs = match case.change {
        OwnerCancel | OwnerAfter | WrongReceiver => vec![decoy.clone()],
        WrongPosition => vec![owner.clone(), decoy.clone()],
        Shifted => vec![decoy.clone(), owner.clone()],
        _ => vec![owner.clone()],
    };
    let mut builder = TransactionBuilder::default();
    for lock in inputs {
        let cell = packed::CellOutput::new_builder().lock(lock).capacity(PRINCIPAL).build();
        let prev = ctx.create_cell(cell, Bytes::new());
        builder = builder.input(packed::CellInput::new_builder().previous_output(prev).build());
    }
    for lock in outputs {
        let cell = packed::CellOutput::new_builder().lock(lock).capacity(case.capacity).type_(ty.clone().pack()).build();
        builder = builder.output(cell).output_data(data.clone().pack());
    }
    let tx = ctx.complete_tx(builder.build());
    observe(&ctx, &tx, &dex, ScriptGroupType::Lock, elf, case.expected_rust_exit == 0)
}

#[test]
fn original_and_translated_order_lock() {
    let program = cellscript::compile_file_with_entry_lock(
        "src/order.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "unlock",
    )
    .unwrap();
    program.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let reference = std::fs::read("target/dex-lock").expect("run ./scripts/reference.sh");
    let mut rows = vec![];
    for spec in fixtures() {
        eprintln!("checking {}", spec.name);
        let a = run(&reference, spec);
        assert_eq!(a["exit"], spec.expected_rust_exit);
        let b = run(translated, spec);
        assert_eq!(b["exit"], a["exit"]);
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        rows.push(json!({"fixture":spec,"upstream":a,"cellscript":b}));
    }
    let output = serde_json::to_string_pretty(&rows).unwrap() + "\n";
    std::fs::write("target/orders.json", output).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string("docs/orders.json").unwrap()).unwrap(), json!(rows));
}

fn decimal<S: serde::Serializer>(value: &u128, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&value.to_string())
}

// Match typed business requests. Old parser failures remain in the original suite.
#[test]
fn native_terms() {
    let reference = std::fs::read("target/dex-lock").unwrap();
    let legacy = std::fs::read("target/artifacts/order.elf").unwrap();
    let native = std::fs::read("target/artifacts/native.elf").unwrap();
    let mut rows = vec![];
    let mut excluded = vec![];
    for spec in fixtures() {
        if matches!(spec.change, Variation::InvalidOwner | Variation::ShortPrice | Variation::ShortUnit | Variation::TrailingArgs) {
            excluded.push(spec.name);
            continue;
        }
        eprintln!("native terms {}", spec.name);
        let a = run(&reference, spec);
        let b = run(&legacy, spec);
        let c = execute(&native, spec, Encoding::Native);
        assert_eq!(a["exit"], spec.expected_rust_exit);
        rows.push(json!({"fixture":spec,"upstream":a,"interoperable":b,"native":c}));
    }
    assert_eq!((rows.len(), excluded.len()), (25, 4));
    let mut malformed = vec![];
    for (name, encoding) in [
        ("empty", Encoding::Truncated(0)),
        ("short owner", Encoding::Truncated(31)),
        ("short quote", Encoding::Truncated(48)),
        ("short unit", Encoding::Truncated(80)),
        ("trailing field", Encoding::Trailing),
        ("unexpected unit", Encoding::UnexpectedUnit),
    ] {
        let result = execute(&native, order(name, 1, Variation::Normal), encoding);
        malformed.push(json!({"case":name,"native":result}));
    }
    let evidence = json!({"mapped":rows,"upstream_wire_only":excluded,"native_wire_only":malformed});
    std::fs::write("target/native-orders.json", serde_json::to_string_pretty(&evidence).unwrap() + "\n").unwrap();
    let saved: Value = serde_json::from_slice(&std::fs::read("docs/native-orders.json").unwrap()).unwrap();
    assert_eq!(evidence, saved);
}

#[test]
fn native_owner_comparison_cost() {
    let elf = std::fs::read("target/artifacts/native.elf").unwrap();
    let case = Order { setup: 2, quote: WIDE - 1, tokens: WIDE, ..order("token after unrelated input", 0, Variation::Shifted) };
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let owner = ctx.build_script(&aux, vec![0x31; 20].into()).unwrap().calc_script_hash();
    let mut observations = vec![];
    // Same width and setup. Only one byte in the unrelated Lock arguments changes.
    let mut costs = [0u64; 2];
    for (first, expected_prefix, limit) in [(0u8, 0, 14_692), (128u8, 1, 14_708)] {
        let mut args = vec![0x32; 20];
        args[..4].copy_from_slice(&[first, 0, 0, 0]);
        let decoy = ctx.build_script(&aux, Bytes::from(args.clone())).unwrap().calc_script_hash();
        let equal = owner.as_slice().iter().zip(decoy.as_slice()).take_while(|(x, y)| x == y).count();
        assert_eq!(equal, expected_prefix);
        let data = execute_with_decoy(&elf, case, Encoding::Native, args);
        let order = hex::decode(data["script_hash"].as_str().unwrap()).unwrap();
        assert_ne!(order[0], decoy.as_slice()[0]);
        assert_eq!(data["exit"], 0);
        let cycles = data["group_cycles"].as_u64().unwrap();
        assert!((1..=limit).contains(&cycles), "prefix {equal} cost {cycles} cycles, limit {limit}");
        costs[equal] = cycles;
        observations.push(data);
    }
    // An optimized comparison can stop depending on the first unequal byte.
    assert!(costs[0].abs_diff(costs[1]) <= 16, "owner comparison costs {costs:?}");
    eprintln!("owner comparison cycles by matching prefix length {costs:?}");
    for field in ["script_hash", "elf_sha256", "stack_bytes", "touched_bytes", "tx_bytes", "exit"] {
        assert_eq!(observations[0][field], observations[1][field]);
    }
}
/// Multiple defects are intentional. Remove the earliest failure to expose
/// the next one. These controls have their own denominator.
#[test]
fn rejection_order() {
    use Variation::*;
    let overflow = |name, change, setup, code| Order { quote: u128::MAX, setup, ..order(name, code, change) };
    let cases = [
        overflow("malformed owner before setup", InvalidOwner, 8, 4),
        overflow("setup before recipient", WrongReceiver, 8, 9),
        overflow("recipient before total", WrongReceiver, 0, 6),
        overflow("total before minimum", Normal, 0, 10),
        Order { quote: PRICE + 1, ..order("minimum after valid total", 7, Normal) },
        order("payment complete", 0, Normal),
        Order { setup: 2, tokens: PRICE - 1, ..order("unit before token amount", 11, WrongUnit) },
        Order { setup: 2, tokens: PRICE - 1, ..order("amount after correct unit", 12, Normal) },
        Order { setup: 2, ..order("token payment complete", 0, Normal) },
        overflow("setup before owner cancellation", OwnerAfter, 1, 9),
        overflow("owner cancellation before total", OwnerAfter, 0, 0),
    ];
    let program = cellscript::compile_file_with_entry_lock(
        "src/order.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "unlock",
    )
    .unwrap();
    program.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let reference = std::fs::read("target/dex-lock").unwrap();
    let mut rows = vec![];
    for spec in cases {
        let upstream = run(&reference, spec);
        let cellscript = run(translated, spec);
        assert_eq!(upstream["exit"], spec.expected_rust_exit, "{}", spec.name);
        assert_eq!(upstream["tx_bytes"], cellscript["tx_bytes"]);
        assert_eq!(cellscript["exit"], spec.expected_rust_exit, "{}", spec.name);
        rows.push(json!({"fixture":spec,"upstream":upstream,"cellscript":cellscript}));
    }
    std::fs::write("target/rejection-order.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string("docs/rejection-order.json").unwrap()).unwrap(), json!(rows));
}
