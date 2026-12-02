use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn packaged_binary_preserves_shared_attachment_flow_across_process_restart() {
    let profile = TempProfile::new();
    let executable = env!("CARGO_BIN_EXE_cabinet-desktop-shell");

    let initial = Command::new(executable)
        .arg("--packaged-data-preservation-smoke")
        .arg(&profile.path)
        .output()
        .expect("run packaged data-preservation initial stage");
    assert!(
        initial.status.success(),
        "initial exit={:?}, stdout={}",
        initial.status.code(),
        String::from_utf8_lossy(&initial.stdout)
    );
    assert_eq!(
        String::from_utf8_lossy(&initial.stdout).trim(),
        "packaged_data_preservation=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true"
    );
    assert!(initial.stderr.is_empty());

    let restarted = Command::new(executable)
        .arg("--packaged-data-preservation-smoke-restart")
        .arg(&profile.path)
        .output()
        .expect("run packaged data-preservation restart stage");
    assert!(
        restarted.status.success(),
        "restart exit={:?}, stdout={}",
        restarted.status.code(),
        String::from_utf8_lossy(&restarted.stdout)
    );
    assert_eq!(
        String::from_utf8_lossy(&restarted.stdout).trim(),
        "packaged_data_preservation_restart=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true"
    );
    assert!(restarted.stderr.is_empty());
}

struct TempProfile {
    path: PathBuf,
}

impl TempProfile {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-package-preservation-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("synthetic profile");
        Self { path }
    }
}

impl Drop for TempProfile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
