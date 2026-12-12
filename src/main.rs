use camino::Utf8Path;
use cellscript::CompileOptions;
use cellscript_artifact_checker::{CheckerBudgets, check_bundle};
use sha2::{Digest, Sha256};
use std::fs;

fn main() {
    for name in ["main", "order"] {
        let src = format!("src/{name}.cell");
        let file = Utf8Path::new("target/artifacts").join(format!("{name}.elf"));
        let opts = CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() };
        let program = if name == "order" {
            cellscript::compile_file_with_entry_lock(src.as_str(), opts, "unlock")
        } else {
            cellscript::compile_file_with_entry_action(src.as_str(), opts, "verify")
        }
        .unwrap_or_else(|e| panic!("{src}: {e:?}"));
        if name != "main" {
            let abi = program.metadata.typed_semantics.failure_abi.as_ref().expect("selected artifact needs its Failure ABI");
            assert_eq!(abi.schema, cellscript_artifact_checker::FAILURE_ABI_SCHEMA);
            assert!(!abi.assignments.is_empty());
            assert!(abi.assignments.iter().all(|assignment| assignment.exit != 0));
        }
        program.write_to_path(&file).unwrap();
        let meta = program.default_metadata_path(&file);
        program.write_metadata_to_path(&meta).unwrap();
        let (record, map) = program.write_verified_artifact_sidecars(&file).unwrap().unwrap();
        let report = check_bundle(
            &fs::read(&file).unwrap(),
            &fs::read(meta).unwrap(),
            &fs::read(record).unwrap(),
            &fs::read(map).unwrap(),
            &CheckerBudgets::default(),
        )
        .unwrap();
        assert!(!report.semantic_equivalence_claimed);
        let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
        println!(
            "{name}   bytes={}   sha256={}   proof_records={}   strict_issues={}",
            program.artifact_bytes.len(),
            hex::encode(Sha256::digest(&program.artifact_bytes)),
            program.metadata.runtime.proof_plan.len(),
            strict.issue_count
        );
        assert_eq!(strict.issue_count, 0, "{:?}", strict.issues);
        for issue in strict.issues {
            println!("  {issue:?}");
        }
    }
}
