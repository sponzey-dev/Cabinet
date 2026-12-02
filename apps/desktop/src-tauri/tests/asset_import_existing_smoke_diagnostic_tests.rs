use std::io::Read;
use std::path::PathBuf;
use std::collections::BTreeMap;

use cabinet_desktop_shell::DesktopAssetImportSelectionRuntime;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DiagnosticInput {
    app_data_root: PathBuf,
    operation_id: String,
}

// Explicit bootstrap input only. This helper is invoked separately on the
// synthetic profile from task052; normal unit tests never inspect host profiles.
#[test]
#[ignore = "requires explicit synthetic smoke profile on stdin; task052 invokes this helper directly"]
fn completed_import_status_on_existing_synthetic_smoke_profile() {
    let mut input = String::new();
    std::io::stdin().take(4097).read_to_string(&mut input).unwrap();
    assert!(input.len() <= 4096, "diagnostic input exceeds bound");
    let input: DiagnosticInput = serde_json::from_str(&input).unwrap();
    let root = std::fs::canonicalize(&input.app_data_root).unwrap();
    let parent = root.parent().unwrap();
    assert_eq!(parent, std::path::Path::new("/private/tmp"));
    assert!(root.file_name().unwrap().to_str().unwrap().starts_with("cabinet-assets-app-smoke."));
    assert!(root.join("smoke-fixtures/sanitized-smoke-portrait.png").is_file());
    assert!(!input.operation_id.is_empty());
    let before = preserved_document_state(&root);
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4).unwrap();
    let status = runtime.status("workspace-1", &input.operation_id);
    println!("synthetic_import_status={} repair_required={} retryable={} error_code={}",
        status.state.as_deref().unwrap_or("none"), status.repair_required, status.retryable,
        status.error_code.as_deref().unwrap_or("none"));
    assert!(status.ok, "synthetic import status failed");
    assert!(!status.repair_required, "synthetic completed import still requires projection repair");
    assert_eq!(status.state.as_deref(), Some("completed"));
    assert!(before == preserved_document_state(&root), "status changed document, history, pointer or association bytes");
}

fn preserved_document_state(root: &std::path::Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn collect(path: &std::path::Path, records: &mut BTreeMap<PathBuf, Vec<u8>>) {
        if !path.exists() { return; }
        let metadata = std::fs::symlink_metadata(path).unwrap();
        assert!(!metadata.file_type().is_symlink(), "synthetic protected state contains a redirect");
        if metadata.is_dir() {
            for entry in std::fs::read_dir(path).unwrap() { collect(&entry.unwrap().path(), records); }
        } else {
            let mut bytes = Vec::new();
            std::fs::File::open(path).unwrap().take(10 * 1024 * 1024 + 1).read_to_end(&mut bytes).unwrap();
            assert!(bytes.len() <= 10 * 1024 * 1024, "synthetic preserved record exceeds bound");
            records.insert(path.to_path_buf(), bytes);
        }
    }
    let mut records = BTreeMap::new();
    for directory in ["authoring-current", "document-current-pointers", "authoring-current-version", "document-versions", "assets/associations"] {
        collect(&root.join(directory), &mut records);
    }
    assert!(!records.is_empty(), "synthetic profile must contain protected document state");
    records
}
