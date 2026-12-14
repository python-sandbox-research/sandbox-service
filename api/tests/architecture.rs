use std::fs;
use std::path::Path;
use std::process::Command;
#[test]
fn domain_and_application_compile_with_only_the_standard_library() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("core-boundary-{}", std::process::id()));
    fs::create_dir_all(&temporary).unwrap();
    let source = temporary.join("core.rs");
    fs::write(&source, format!("pub mod executions {{ #[path = {:?}] pub mod domain; #[path = {:?}] pub mod application; }}",
        root.join("src/executions/domain/mod.rs"), root.join("src/executions/application/mod.rs"))).unwrap();
    let output = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=sandbox_core_boundary",
        ])
        .arg(&source)
        .arg("--out-dir")
        .arg(&temporary)
        .output()
        .unwrap();
    fs::remove_dir_all(temporary).unwrap();
    assert!(
        output.status.success(),
        "Core depends on an outer layer or external crate: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
