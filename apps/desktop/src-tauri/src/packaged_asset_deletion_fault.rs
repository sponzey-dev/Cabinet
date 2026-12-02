use std::path::Path;

pub(crate) fn apply_deletion_fault_stage(
    initial_mode: bool,
    root: Option<&Path>,
    stage: &str,
) -> Result<(), &'static str> {
    if !matches!(stage, "unused-delete-fault-arm" | "unused-delete-fault-disarm") {
        return Ok(());
    }
    if !initial_mode { return Err("PACKAGED_DELETE_FAULT_DISABLED"); }
    let root = root.ok_or("PACKAGED_DELETE_FAULT_ROOT_MISSING")?;
    let root_metadata = std::fs::symlink_metadata(root).map_err(|_| "PACKAGED_DELETE_FAULT_ROOT_INVALID")?;
    if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
        return Err("PACKAGED_DELETE_FAULT_ROOT_INVALID");
    }
    let canonical = root.canonicalize().map_err(|_| "PACKAGED_DELETE_FAULT_ROOT_INVALID")?;
    let name = canonical.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let named_fixture = ["cabinet-assets-app-smoke.", "cabinet-package-ui-", "cabinet-deletion-fault-"]
        .iter().any(|prefix| name.starts_with(prefix) && name.len() > prefix.len());
    let parent = canonical.parent().ok_or("PACKAGED_DELETE_FAULT_ROOT_INVALID")?;
    let system_tmp = Path::new("/tmp").canonicalize().ok();
    let mac_tmp = parent.strip_prefix("/private/var/folders").ok().is_some_and(|relative| {
        let components: Vec<_> = relative.components().collect();
        components.len() == 3 && components[2].as_os_str() == "T"
            && components[0].as_os_str().to_str().is_some_and(|part| part.len() == 2)
    });
    if !named_fixture || !(system_tmp.as_deref() == Some(parent) || mac_tmp) {
        return Err("PACKAGED_DELETE_FAULT_ROOT_INVALID");
    }
    let path = root.join("search-projection.sqlite");
    let metadata = std::fs::symlink_metadata(&path).map_err(|_| "PACKAGED_DELETE_FAULT_DATABASE_INVALID")?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err("PACKAGED_DELETE_FAULT_DATABASE_INVALID");
    }
    let mut db = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|_| "PACKAGED_DELETE_FAULT_DATABASE_UNAVAILABLE")?;
    db.busy_timeout(std::time::Duration::ZERO).map_err(|_| "PACKAGED_DELETE_FAULT_DATABASE_UNAVAILABLE")?;
    let transaction = db.transaction().map_err(|_| "PACKAGED_DELETE_FAULT_DATABASE_UNAVAILABLE")?;
    if stage == "unused-delete-fault-arm" {
        let count: i64 = transaction.query_row(
            "SELECT count(*) FROM asset_projection_keys WHERE workspace='workspace-1' AND asset='2142f54f2bd88700b1fdf7eb233fb97568eaba7a4e1d5faa03a8993eaa320b5a'",
            [], |row| row.get(0),
        ).map_err(|_| "PACKAGED_DELETE_FAULT_FIXTURE_INVALID")?;
        if count != 1 { return Err("PACKAGED_DELETE_FAULT_FIXTURE_INVALID"); }
        transaction.execute_batch("CREATE TRIGGER cabinet_unused_delete_smoke_failure BEFORE DELETE ON asset_projection_keys WHEN OLD.workspace='workspace-1' AND OLD.asset='2142f54f2bd88700b1fdf7eb233fb97568eaba7a4e1d5faa03a8993eaa320b5a' BEGIN SELECT RAISE(ABORT,'synthetic deletion failure'); END;")
            .map_err(|_| "PACKAGED_DELETE_FAULT_ARM_FAILED")?;
    } else {
        transaction.execute_batch("DROP TRIGGER IF EXISTS cabinet_unused_delete_smoke_failure;")
            .map_err(|_| "PACKAGED_DELETE_FAULT_DISARM_FAILED")?;
    }
    transaction.commit().map_err(|_| "PACKAGED_DELETE_FAULT_COMMIT_FAILED")?;
    Ok(())
}
