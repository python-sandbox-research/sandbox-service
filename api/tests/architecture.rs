use std::fs;
use std::path::Path;
use std::process::Command;
#[test]
fn domain_and_application_compile_with_only_std_and_uuid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("core-boundary-{}", std::process::id()));
    fs::create_dir_all(&temporary).unwrap();
    let source = temporary.join("core.rs");
    fs::write(&source, format!("pub mod executions {{ #[path = {:?}] pub mod domain; #[path = {:?}] pub mod application; }}",
        root.join("src/executions/domain/mod.rs"), root.join("src/executions/application/mod.rs"))).unwrap();
    fs::write(
        temporary.join("Cargo.toml"),
        format!(
            r#"
[workspace]
[package]
name = "boundary_check"
version = "0.0.0"
edition = "2024"
[lib]
path = {source:?}
[dependencies]
uuid = "1"
"#
        ),
    )
    .unwrap();
    let output = Command::new(env!("CARGO"))
        .current_dir(&temporary)
        .args(["check", "--offline", "--target-dir", "target"])
        .output()
        .unwrap();
    fs::remove_dir_all(temporary).unwrap();
    assert!(
        output.status.success(),
        "Core failed to compile in isolation: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
