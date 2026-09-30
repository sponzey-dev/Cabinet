use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};

#[test]
fn release_bundle_config_declares_the_supported_macos_26_arm64_baseline() {
    let config = release_config();
    let bundle = &config["bundle"];
    let macos = &bundle["macOS"];

    assert_eq!(config["productName"], "Sponzey Cabinet");
    assert_eq!(config["identifier"], "com.sponzey.cabinet");
    assert_eq!(config["version"], "1.0.0");
    assert_eq!(bundle["targets"], json!(["app", "dmg"]));
    assert_eq!(bundle["icon"], json!(["icons/sponzey-cabinet-icon-v1.icns"]));
    assert_eq!(
        bundle["resources"]["../resources/THIRD_PARTY_NOTICES.txt"],
        "THIRD_PARTY_NOTICES.txt"
    );
    assert_eq!(macos["minimumSystemVersion"], "26.0");
    assert_eq!(macos["bundleVersion"], "1");
}

fn release_config() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let source = fs::read_to_string(path).expect("release config");
    serde_json::from_str(&source).expect("valid Tauri JSON config")
}
