#![cfg(feature = "p1-fts5")]

use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::asset_search_index::{
    AssetSearchProjectionPresenceReader, AssetSearchProjectionWriter,
};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn exact_record_readback_rejects_residual_locator_map_and_duplicate_rows() {
    use cabinet_ports::asset_search_index::{AssetSearchError, AssetSearchProjectionRecordReader};
    for sql in [
        "DELETE FROM asset_projection_keys",
        "UPDATE knowledge_resource_map SET resource='invalid-resource'",
        "INSERT INTO asset_search_fts(workspace,asset,file_name,media_type,byte_size) SELECT workspace,asset,file_name,media_type,byte_size FROM asset_search_fts",
        "UPDATE asset_search_fts SET file_name=printf('%070000d',1)",
        "UPDATE asset_search_fts SET media_type=upper(media_type)",
        "UPDATE asset_search_fts SET byte_size=-1",
    ] {
        let root = TempRoot::new();
        let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
        index
            .upsert_asset_projection(&workspace("w"), record('a'))
            .unwrap();
        rusqlite::Connection::open(root.db())
            .unwrap()
            .execute(sql, [])
            .unwrap();
        assert_eq!(
            index.read_asset_projection(&workspace("w"), &asset('a')),
            Err(AssetSearchError::CorruptedIndex)
        );
    }
}

#[test]
fn exact_record_readback_returns_stored_fields_and_verified_absence() {
    use cabinet_ports::asset_search_index::AssetSearchProjectionRecordReader;
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    let expected = record('a');
    index
        .upsert_asset_projection(&workspace("w"), expected.clone())
        .unwrap();
    assert_eq!(
        index
            .read_asset_projection(&workspace("w"), &asset('a'))
            .unwrap(),
        Some(expected.metadata().clone())
    );
    assert!(
        index
            .read_asset_projection(&workspace("other"), &asset('a'))
            .unwrap()
            .is_none()
    );
    index
        .delete_asset_projection(&workspace("w"), &asset('a'))
        .unwrap();
    assert!(
        index
            .read_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
            .is_none()
    );
}

#[test]
fn exact_identity_is_workspace_scoped_and_survives_restart_delete_and_reinsert() {
    let root = TempRoot::new();
    let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
    index
        .upsert_asset_projection(&workspace("w"), record('a'))
        .unwrap();
    index
        .upsert_asset_projection(&workspace("other"), record('a'))
        .unwrap();
    assert!(
        index
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
    assert!(
        !index
            .contains_asset_projection(&workspace("w"), &asset('b'))
            .unwrap()
    );
    drop(index);
    let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
    assert!(
        index
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
    index
        .delete_asset_projection(&workspace("w"), &asset('a'))
        .unwrap();
    drop(index);
    let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
    assert!(
        !index
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
    assert!(
        index
            .contains_asset_projection(&workspace("other"), &asset('a'))
            .unwrap()
    );
    index
        .upsert_asset_projection(&workspace("w"), record('a'))
        .unwrap();
    assert!(
        index
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
}

#[test]
fn orphan_fts_key_or_resource_is_present_until_exact_cleanup() {
    for remaining in ["fts", "key", "resource"] {
        let root = TempRoot::new();
        let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
        index
            .upsert_asset_projection(&workspace("w"), record('a'))
            .unwrap();
        let connection = rusqlite::Connection::open(root.db()).unwrap();
        if remaining != "fts" {
            connection
                .execute("DELETE FROM asset_search_fts", [])
                .unwrap();
        }
        if remaining != "key" {
            connection
                .execute("DELETE FROM asset_projection_keys", [])
                .unwrap();
        }
        if remaining != "resource" {
            connection
                .execute("DELETE FROM knowledge_resource_map", [])
                .unwrap();
        }
        assert!(
            index
                .contains_asset_projection(&workspace("w"), &asset('a'))
                .unwrap(),
            "{remaining}"
        );
        index
            .delete_asset_projection(&workspace("w"), &asset('a'))
            .unwrap();
        assert!(
            !index
                .contains_asset_projection(&workspace("w"), &asset('a'))
                .unwrap(),
            "{remaining}"
        );
    }
}

#[test]
fn mismatched_key_rowid_never_deletes_a_different_asset_or_workspace() {
    let root = TempRoot::new();
    let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
    index
        .upsert_asset_projection(&workspace("w"), record('a'))
        .unwrap();
    index
        .upsert_asset_projection(&workspace("w"), record('b'))
        .unwrap();
    index
        .upsert_asset_projection(&workspace("other"), record('a'))
        .unwrap();
    let connection = rusqlite::Connection::open(root.db()).unwrap();
    connection.execute("UPDATE asset_projection_keys SET rowid=(SELECT rowid FROM asset_search_fts WHERE workspace='w' AND asset=?1) WHERE workspace='w' AND asset=?2", rusqlite::params![asset('b').as_str(), asset('a').as_str()]).unwrap();
    index
        .delete_asset_projection(&workspace("w"), &asset('a'))
        .unwrap();
    assert!(
        !index
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
    assert!(
        index
            .contains_asset_projection(&workspace("w"), &asset('b'))
            .unwrap()
    );
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM asset_search_fts WHERE workspace='w' AND asset=?1",
            [asset('b').as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
    assert!(
        index
            .contains_asset_projection(&workspace("other"), &asset('a'))
            .unwrap()
    );
}

#[test]
fn duplicate_fts_identity_rows_are_all_removed() {
    let root = TempRoot::new();
    let mut index = Fts5SearchIndex::open(&root.db()).unwrap();
    index
        .upsert_asset_projection(&workspace("w"), record('a'))
        .unwrap();
    let connection = rusqlite::Connection::open(root.db()).unwrap();
    connection.execute("INSERT INTO asset_search_fts(workspace,asset,file_name,media_type,byte_size) SELECT workspace,asset,file_name,media_type,byte_size FROM asset_search_fts", []).unwrap();
    index
        .delete_asset_projection(&workspace("w"), &asset('a'))
        .unwrap();
    assert!(
        !index
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
    drop(index);
    assert!(
        !Fts5SearchIndex::open(&root.db())
            .unwrap()
            .contains_asset_projection(&workspace("w"), &asset('a'))
            .unwrap()
    );
}

#[test]
fn unavailable_projection_table_cannot_be_reported_absent() {
    for table in [
        "asset_search_fts",
        "asset_projection_keys",
        "knowledge_resource_map",
    ] {
        let root = TempRoot::new();
        let index = Fts5SearchIndex::open(&root.db()).unwrap();
        rusqlite::Connection::open(root.db())
            .unwrap()
            .execute(&format!("DROP TABLE {table}"), [])
            .unwrap();
        assert!(
            index
                .contains_asset_projection(&workspace("w"), &asset('a'))
                .is_err()
        );
    }
}

#[test]
fn exact_presence_and_complete_delete_performance() {
    let workspace = workspace("w");
    let mut index = Fts5SearchIndex::in_memory().unwrap();
    for i in 0..10_000 {
        index
            .upsert_asset_projection(
                &workspace,
                record_for_id(AssetId::from_sha256_hex(&format!("{i:064x}")).unwrap()),
            )
            .unwrap();
    }
    let target = AssetId::from_sha256_hex(&format!("{:064x}", 9999)).unwrap();
    let absent = AssetId::from_sha256_hex(&format!("{:064x}", 10001)).unwrap();
    for (name, id, expected) in [("positive", &target, true), ("absent", &absent, false)] {
        let mut samples = Vec::new();
        for i in 0..25 {
            let start = std::time::Instant::now();
            assert_eq!(
                index.contains_asset_projection(&workspace, id).unwrap(),
                expected
            );
            if i >= 5 {
                samples.push(start.elapsed());
            }
        }
        samples.sort();
        let p95 = samples[18];
        eprintln!(
            "asset_exact_presence target={name} assets=10000 warmups=5 samples=20 p95_ms={:.3}",
            p95.as_secs_f64() * 1000.0
        );
        assert!(p95 <= std::time::Duration::from_millis(300));
    }
    let mut samples = Vec::new();
    for i in 0..25 {
        index
            .upsert_asset_projection(&workspace, record_for_id(target.clone()))
            .unwrap();
        let start = std::time::Instant::now();
        index.delete_asset_projection(&workspace, &target).unwrap();
        assert!(
            !index
                .contains_asset_projection(&workspace, &target)
                .unwrap()
        );
        if i >= 5 {
            samples.push(start.elapsed());
        }
    }
    samples.sort();
    let p95 = samples[18];
    eprintln!(
        "asset_complete_delete assets=10000 warmups=5 samples=20 p95_ms={:.3}",
        p95.as_secs_f64() * 1000.0
    );
    assert!(p95 <= std::time::Duration::from_millis(300));
}

fn workspace(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).unwrap()
}
fn asset(value: char) -> AssetId {
    AssetId::from_sha256_hex(&value.to_string().repeat(64)).unwrap()
}
fn record(value: char) -> AssetCatalogRecord {
    record_for_id(asset(value))
}
fn record_for_id(id: AssetId) -> AssetCatalogRecord {
    let media = AssetMediaType::new("application/pdf").unwrap();
    AssetCatalogRecord::new(
        AssetMetadata::new(
            id,
            AssetFileName::new("fixture.pdf").unwrap(),
            media.clone(),
            32,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::for_media_type(&media),
        AssetExtractionStatus::NotRequested,
    )
    .unwrap()
}
struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "cabinet-fts-presence-{}-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test"),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn db(&self) -> PathBuf {
        self.0.join("search.sqlite")
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
