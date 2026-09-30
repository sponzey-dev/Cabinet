use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};

#[test]
fn desktop_release_config_uses_a_bounded_local_csp_and_core_only_capability() {
    let config = json_file("tauri.conf.json");
    let csp = config["app"]["security"]["csp"]
        .as_str()
        .expect("configured CSP");

    for source in [
        "default-src 'self'",
        "connect-src 'self' ipc: http://ipc.localhost blob:",
        "img-src 'self' asset: http://asset.localhost blob: data:",
        "style-src 'self' 'unsafe-inline'",
    ] {
        assert!(csp.contains(source), "missing required CSP source: {source}");
    }
    for forbidden in ["https:", "http://*", "*", "unsafe-eval"] {
        assert!(!csp.contains(forbidden), "forbidden CSP source: {forbidden}");
    }

    let capability = json_file("capabilities/default.json");
    assert_eq!(capability["windows"], json!(["main"]));
    assert_eq!(capability["permissions"], json!(["core:default"]));
}

fn json_file(relative_path: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    serde_json::from_str(&fs::read_to_string(path).expect("config source")).expect("valid JSON")
}
