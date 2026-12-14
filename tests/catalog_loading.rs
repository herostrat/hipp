use hipp::profiles::catalog::Catalog;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("hipp-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const STANDARD: &str = r#"{
    "schema_version": 1,
    "scope": {"level": "standard", "id": "mccs"},
    "registers": [{"address": "10", "name": "Baseline brightness"}]
}"#;

#[test]
fn checkout_binary_finds_its_catalog_from_another_working_directory() {
    let scratch = Scratch::new();
    let checkout = scratch.0.join("checkout");
    let build = checkout.join("target/debug");
    let layers = checkout.join("profiles/layers");
    fs::create_dir_all(&build).unwrap();
    fs::create_dir_all(&layers).unwrap();
    fs::write(checkout.join("Cargo.toml"), "").unwrap();
    fs::write(layers.join("mccs.json"), STANDARD).unwrap();
    let binary = build.join(if cfg!(windows) { "hipp.exe" } else { "hipp" });
    let original = env!("CARGO_BIN_EXE_hipp");
    if fs::hard_link(original, &binary).is_err() {
        fs::copy(original, &binary).unwrap();
    }

    let result = Command::new(binary)
        .current_dir(&scratch.0)
        .args(["info", "10"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let register: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(register["name"], "Baseline brightness");
}

#[test]
fn copied_binary_outside_a_checkout_uses_the_bundled_catalog() {
    let scratch = Scratch::new();
    let binary = scratch
        .0
        .join("tmp/bin")
        .join(if cfg!(windows) { "hipp.exe" } else { "hipp" });
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hipp"), &binary).unwrap();

    let result = Command::new(binary)
        .current_dir(&scratch.0)
        .args([
            "info",
            "10",
            "--monitor",
            "TST:0001:unknown",
            "--model-name",
            "X",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    // An installed catalog, when present, takes precedence over the bundled
    // one, so only require that register 10 resolved from some catalog.
    let register: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(
        register["name"]
            .as_str()
            .is_some_and(|name| !name.is_empty())
    );
}

#[test]
fn info_picks_up_new_manufacturer_layer_without_rebuilding() {
    let scratch = Scratch::new();
    fs::write(scratch.0.join("mccs.json"), STANDARD).unwrap();
    let name = || {
        let result = Command::new(env!("CARGO_BIN_EXE_hipp"))
            .args(["info", "10", "--monitor", "TST:0001:unknown", "--catalog"])
            .arg(&scratch.0)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap()["name"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(name(), "Baseline brightness");

    fs::create_dir(scratch.0.join("test")).unwrap();
    fs::write(
        scratch.0.join("test/vendor.json"),
        r#"{
            "schema_version": 1,
            "scope": {"level": "vendor", "id": "test", "match": [{"mfg": "TST"}]},
            "registers": [{
                "address": "10",
                "name": "Test display brightness",
                "access": {"mode": "read_only", "write_risk": "not_applicable", "data_kind": "scalar"}
            }]
        }"#,
    )
    .unwrap();
    assert_eq!(name(), "Test display brightness");
}

#[test]
fn malformed_catalog_files_report_their_location() {
    let scratch = Scratch::new();
    fs::write(scratch.0.join("mccs.json"), STANDARD).unwrap();
    let invalid = scratch.0.join("bad.json");
    fs::write(&invalid, "{").unwrap();
    let error = Catalog::load(&scratch.0).unwrap_err();
    assert!(
        error.contains("bad.json") && error.contains("line 1"),
        "{error}"
    );
}

#[test]
fn oversized_catalog_files_are_rejected_before_parsing() {
    let scratch = Scratch::new();
    fs::write(scratch.0.join("mccs.json"), STANDARD).unwrap();
    fs::File::create(scratch.0.join("oversized.json"))
        .unwrap()
        .set_len(1024 * 1024 + 1)
        .unwrap();
    let error = Catalog::load(&scratch.0).unwrap_err();
    assert!(
        error.contains("oversized.json") && error.contains("limit"),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_catalog_roots_directories_and_files() {
    use std::os::unix::fs::symlink;

    let scratch = Scratch::new();
    let catalog = scratch.0.join("catalog");
    fs::create_dir(&catalog).unwrap();
    fs::write(catalog.join("mccs.json"), STANDARD).unwrap();
    let alias = scratch.0.join("alias");
    symlink(&catalog, &alias).unwrap();
    assert!(Catalog::load(&alias).is_err());

    let alias = catalog.join("vendor");
    symlink(&scratch.0, &alias).unwrap();
    assert!(
        Catalog::load(&catalog)
            .unwrap_err()
            .contains("symbolic link")
    );
    fs::remove_file(alias).unwrap();

    symlink("mccs.json", catalog.join("alias.json")).unwrap();
    assert!(
        Catalog::load(&catalog)
            .unwrap_err()
            .contains("symbolic link")
    );
}
