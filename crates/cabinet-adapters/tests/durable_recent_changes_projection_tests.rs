use cabinet_adapters::durable_recent_changes_projection::DurableRecentChangesProjection;
use cabinet_domain::{
    document::DocumentId,
    projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity},
    version::VersionId,
    workspace::WorkspaceId,
};
use cabinet_ports::knowledge_recent_changes_projection::{
    KnowledgeRecentChangesProjectionPort, KnowledgeRecentChangesProjectionPortError,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_TEMP_ROOT: AtomicU64 = AtomicU64::new(0);

#[test]
fn durable_projection_rejects_missing_time_and_removes_deleted_current_document() {
    let root = temp_root();
    let mut projection = DurableRecentChangesProjection::new(root.clone());
    let untimed = identity();
    assert_eq!(
        projection.replace_current_document_change(untimed),
        Err(KnowledgeRecentChangesProjectionPortError::MissingOccurredAt)
    );
    projection
        .replace_current_document_change(
            identity()
                .with_occurred_at_epoch_ms(1_723_960_000_123)
                .unwrap(),
        )
        .unwrap();
    projection
        .remove_current_document_change(&workspace(), &document())
        .unwrap();
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn durable_projection_lists_newest_internal_candidates_first() {
    let root = temp_root();
    let mut projection = DurableRecentChangesProjection::new(root.clone());
    projection
        .replace_current_document_change(identity().with_occurred_at_epoch_ms(10).unwrap())
        .unwrap();
    let newer = ProjectionWorkIdentity::for_change(
        workspace(),
        DocumentId::new("document-2").unwrap(),
        VersionId::new("version-2").unwrap(),
        ProjectionKind::Search,
        ProjectionChangeKind::Restored,
    )
    .with_occurred_at_epoch_ms(20)
    .unwrap();
    projection.replace_current_document_change(newer).unwrap();
    let candidates = projection
        .list_current_document_changes(&workspace())
        .unwrap();
    assert_eq!(
        candidates
            .iter()
            .map(|value| value.document_id().as_str())
            .collect::<Vec<_>>(),
        vec!["document-2", "document-1"]
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn durable_projection_fails_closed_for_a_corrupted_version_reference() {
    let root = temp_root();
    let mut projection = DurableRecentChangesProjection::new(root.clone());
    projection
        .replace_current_document_change(identity().with_occurred_at_epoch_ms(10).unwrap())
        .unwrap();
    let path = root
        .join("knowledge-recent-changes")
        .join("776f726b73706163652d31")
        .join("646f63756d656e742d31.change");
    std::fs::write(
        path,
        "schema\t1\nversion\tzz\nchange\tupdated\noccurred_at_epoch_ms\t10\n",
    )
    .unwrap();
    assert_eq!(
        projection.list_current_document_changes(&workspace()),
        Err(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn durable_projection_persists_and_idempotently_removes_asset_change() {
    let root = temp_root();
    let mut projection = DurableRecentChangesProjection::new(root.clone());
    let asset = cabinet_domain::asset::AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    projection.replace_current_asset_change(&workspace(), &asset, cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentAssetChangeKind::Attached, 20).unwrap();
    assert_eq!(
        projection.list_current_asset_changes(&workspace()).unwrap()[0].occurred_at_epoch_ms(),
        20
    );
    projection
        .remove_current_asset_change(&workspace(), &asset)
        .unwrap();
    projection
        .remove_current_asset_change(&workspace(), &asset)
        .unwrap();
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn current_snapshot_marker_changes_when_current_change_projection_changes() {
    let root = temp_root();
    let mut projection = DurableRecentChangesProjection::new(root.clone());
    let before = projection.current_snapshot_marker(&workspace()).unwrap();
    projection
        .replace_current_document_change(identity().with_occurred_at_epoch_ms(10).unwrap())
        .unwrap();
    let after = projection.current_snapshot_marker(&workspace()).unwrap();
    assert_ne!(before, after);
    let _ = std::fs::remove_dir_all(root);
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn document() -> DocumentId {
    DocumentId::new("document-1").unwrap()
}
fn identity() -> ProjectionWorkIdentity {
    ProjectionWorkIdentity::for_change(
        workspace(),
        document(),
        VersionId::new("version-1").unwrap(),
        ProjectionKind::Search,
        ProjectionChangeKind::Updated,
    )
}
fn temp_root() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let sequence = NEXT_TEMP_ROOT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "cabinet-recent-{}-{nonce}-{sequence}",
        std::process::id()
    ))
}
