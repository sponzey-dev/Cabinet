#[path = "../src/packaged_asset_deletion_fault.rs"]
mod packaged_asset_deletion_fault;

use packaged_asset_deletion_fault::apply_deletion_fault_stage;
use rusqlite::Connection;
use std::path::PathBuf;

const UNUSED: &str = "2142f54f2bd88700b1fdf7eb233fb97568eaba7a4e1d5faa03a8993eaa320b5a";
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("cabinet-deletion-fault-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&root).unwrap();
        let db = Connection::open(root.join("search-projection.sqlite")).unwrap();
        db.execute_batch("CREATE TABLE asset_projection_keys(workspace TEXT,asset TEXT);").unwrap();
        db.execute("INSERT INTO asset_projection_keys VALUES ('workspace-1',?1)", [UNUSED]).unwrap();
        db.execute_batch("INSERT INTO asset_projection_keys VALUES ('workspace-1','preserved');").unwrap();
        Self(root)
    }
}
impl Drop for Fixture { fn drop(&mut self) { std::fs::remove_dir_all(&self.0).unwrap(); } }

#[test]
fn initial_fixture_blocks_only_exact_unused_delete_and_disarms() {
    let fixture = Fixture::new();
    apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-arm").unwrap();
    let db = Connection::open(fixture.0.join("search-projection.sqlite")).unwrap();
    assert!(db.execute("DELETE FROM asset_projection_keys WHERE asset=?1", [UNUSED]).is_err());
    assert_eq!(db.execute("DELETE FROM asset_projection_keys WHERE asset='preserved'", []).unwrap(), 1);
    apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-disarm").unwrap();
    assert_eq!(db.execute("DELETE FROM asset_projection_keys WHERE asset=?1", [UNUSED]).unwrap(), 1);
}

#[test]
fn fault_stages_reject_disabled_mode_missing_root_and_symlink_database() {
    let fixture = Fixture::new();
    assert!(apply_deletion_fault_stage(false, Some(&fixture.0), "unused-delete-fault-arm").is_err());
    assert!(apply_deletion_fault_stage(true, None, "unused-delete-fault-arm").is_err());
    assert!(apply_deletion_fault_stage(false, None, "normal-progress").is_ok());
    #[cfg(unix)] {
        std::fs::rename(fixture.0.join("search-projection.sqlite"), fixture.0.join("original.sqlite")).unwrap();
        std::os::unix::fs::symlink(fixture.0.join("original.sqlite"), fixture.0.join("search-projection.sqlite")).unwrap();
        assert!(apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-arm").is_err());
    }
}

#[test]
fn missing_target_and_duplicate_arm_fail_closed_while_disarm_is_idempotent() {
    let fixture = Fixture::new();
    apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-arm").unwrap();
    assert!(apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-arm").is_err());
    apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-disarm").unwrap();
    apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-disarm").unwrap();
    let db = Connection::open(fixture.0.join("search-projection.sqlite")).unwrap();
    db.execute("DELETE FROM asset_projection_keys WHERE asset=?1", [UNUSED]).unwrap();
    assert!(apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-arm").is_err());
    let count: i64 = db.query_row("SELECT count(*) FROM sqlite_master WHERE type='trigger'", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn fault_cannot_mutate_a_profile_outside_the_owned_temporary_namespace() {
    let mut fixture = Fixture::new();
    let outside = fixture.0.with_file_name(format!("not-a-fixture-{}", fixture.0.file_name().unwrap().to_str().unwrap()));
    std::fs::rename(&fixture.0, &outside).unwrap();
    fixture.0 = outside;
    assert!(apply_deletion_fault_stage(true, Some(&fixture.0), "unused-delete-fault-arm").is_err());
    let db = Connection::open(fixture.0.join("search-projection.sqlite")).unwrap();
    let count: i64 = db.query_row("SELECT count(*) FROM sqlite_master WHERE type='trigger'", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}
