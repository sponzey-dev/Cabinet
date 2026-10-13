use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::local_current_document_attachment_projection::{
    LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE,
    LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT, LocalCurrentDocumentAttachmentProjection,
};
use cabinet_domain::asset::{AssetAssociation, AssetId, AssetReference};
use cabinet_domain::document::DocumentId;
use cabinet_domain::version::DocumentRevisionNumber;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::current_document_attachment_projection::{
    CurrentDocumentAttachmentProjectionError, CurrentDocumentAttachmentProjectionOutcome,
    CurrentDocumentAttachmentProjectionRequest, CurrentDocumentAttachmentProjectionWriter,
};

#[test]
fn initial_apply_survives_restart_and_becomes_already_current() {
    let temp = TempRoot::new("initial");
    let request = request(2, vec![reference('a', "A"), reference('b', "B")]);

    let applied = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(request.clone())
        .expect("apply");
    assert_eq!(applied, CurrentDocumentAttachmentProjectionOutcome::Applied);
    assert_associations(&temp, &[('a', "A"), ('b', "B")]);

    let restarted = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(request)
        .expect("restart");
    assert_eq!(
        restarted,
        CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent
    );
    assert_associations(&temp, &[('a', "A"), ('b', "B")]);
}

#[test]
fn aggregate_marker_over_existing_reader_budget_is_rejected_before_publication() {
    let temp = TempRoot::new("aggregate-marker-over-budget");
    let references = (0..150).map(|index| {
        AssetReference::new(AssetId::from_sha256_hex(&format!("{index:064x}")).unwrap(), &"L".repeat(7500)).unwrap()
    }).collect();
    let result = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(request(1, references));
    assert_eq!(result.err(), Some(CurrentDocumentAttachmentProjectionError::InvalidRequest));
    assert!(!marker_path(&temp).exists());
    assert!(!temp.path.join("assets/associations").exists());
}

#[test]
fn newer_full_set_relabels_removes_and_links_while_stale_request_conflicts() {
    let temp = TempRoot::new("replace");
    let mut projection = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone());
    projection
        .replace_current_document_attachments(request(
            2,
            vec![reference('a', "Old A"), reference('b', "B")],
        ))
        .unwrap();

    projection
        .replace_current_document_attachments(request(
            3,
            vec![reference('a', "New A"), reference('c', "C")],
        ))
        .expect("replace");
    assert_associations(&temp, &[('a', "New A"), ('c', "C")]);

    let stale = projection
        .replace_current_document_attachments(request(2, vec![reference('b', "B")]))
        .unwrap_err();
    assert_eq!(stale, CurrentDocumentAttachmentProjectionError::Conflict);
    assert_associations(&temp, &[('a', "New A"), ('c', "C")]);
}

#[test]
fn marker_reader_accepts_exact_budget_and_rejects_one_more_byte_without_writes() {
    let temp = TempRoot::new("marker-exact-byte-budget");
    let desired = request(1, vec![reference('a', "한글 \"quote\" \\path")]);
    LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(desired.clone()).unwrap();
    let mut bytes = fs::read(marker_path(&temp)).unwrap();
    bytes.resize(1024 * 1024, b' ');
    fs::write(marker_path(&temp), &bytes).unwrap();
    assert_eq!(
        LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
            .replace_current_document_attachments(desired.clone()).unwrap(),
        CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent,
    );
    assert_eq!(fs::read(marker_path(&temp)).unwrap(), bytes);
    bytes.push(b' ');
    fs::write(marker_path(&temp), &bytes).unwrap();
    assert_eq!(
        LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
            .replace_current_document_attachments(desired).unwrap_err(),
        CurrentDocumentAttachmentProjectionError::CorruptedProjection,
    );
    assert_eq!(fs::read(marker_path(&temp)).unwrap(), bytes);
    assert_associations(&temp, &[('a', "한글 \"quote\" \\path")]);
}

#[test]
fn applying_marker_resumes_after_partial_catalog_failure() {
    let temp = TempRoot::new("resume");
    let mut projection = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone());
    projection
        .replace_current_document_attachments(request(1, vec![reference('a', "A")]))
        .unwrap();
    let blocked_asset_root = association_asset_root(&temp, 'b');
    fs::create_dir_all(blocked_asset_root.parent().unwrap()).unwrap();
    fs::write(&blocked_asset_root, b"block directory creation").unwrap();
    let desired = request(2, vec![reference('b', "B")]);

    let failed = projection
        .replace_current_document_attachments(desired.clone())
        .unwrap_err();
    assert_eq!(
        failed,
        CurrentDocumentAttachmentProjectionError::StorageUnavailable
    );
    assert!(marker_path(&temp).exists());

    fs::remove_file(blocked_asset_root).unwrap();
    let resumed = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(desired.clone())
        .expect("resume applying");
    assert_eq!(resumed, CurrentDocumentAttachmentProjectionOutcome::Applied);
    assert_associations(&temp, &[('b', "B")]);

    let ready = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(desired)
        .unwrap();
    assert_eq!(
        ready,
        CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent
    );
}

#[test]
fn corrupted_marker_stops_before_catalog_mutation() {
    let temp = TempRoot::new("corrupt");
    let mut catalog = DurableAssetAssociationCatalog::new(temp.path.clone());
    catalog
        .link(&workspace(), association('a', "A"))
        .expect("seed association");
    fs::create_dir_all(marker_path(&temp).parent().unwrap()).unwrap();
    fs::write(marker_path(&temp), b"not-json").unwrap();

    let error = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
        .replace_current_document_attachments(request(2, Vec::new()))
        .unwrap_err();

    assert_eq!(
        error,
        CurrentDocumentAttachmentProjectionError::CorruptedProjection
    );
    assert_associations(&temp, &[('a', "A")]);
}

#[cfg(unix)]
#[test]
fn redirected_marker_cannot_change_current_associations() {
    use std::os::unix::fs::symlink;
    for depth in 0..4 {
        let temp = TempRoot::new(&format!("marker-redirect-{depth}"));
        let foreign = TempRoot::new(&format!("marker-foreign-{depth}"));
        let mut projection = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone());
        projection.replace_current_document_attachments(request(1, vec![reference('a', "A")])).unwrap();
        let leaf = marker_path(&temp);
        let target = match depth {
            0 => temp.path.join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT),
            1 => leaf.parent().unwrap().parent().unwrap().to_path_buf(),
            2 => leaf.parent().unwrap().to_path_buf(),
            _ => leaf.clone(),
        };
        let foreign_target = foreign.path.join("owned-fixture");
        fs::rename(&target, &foreign_target).unwrap();
        symlink(&foreign_target, &target).unwrap();
        let foreign_leaf = if depth == 3 { foreign_target } else { foreign_target.join(leaf.strip_prefix(&target).unwrap()) };
        let before = fs::read(&foreign_leaf).unwrap();
        let result = projection.replace_current_document_attachments(request(2, vec![reference('b', "B")]));
        assert_eq!(result.err(), Some(CurrentDocumentAttachmentProjectionError::CorruptedProjection), "depth={depth}");
        assert_associations(&temp, &[('a', "A")]);
        assert_eq!(fs::read(foreign_leaf).unwrap(), before);
        assert!(fs::symlink_metadata(target).unwrap().file_type().is_symlink());
    }
}

#[cfg(unix)]
#[test]
fn dangling_or_non_directory_marker_namespace_preserves_associations() {
    use std::os::unix::fs::symlink;
    for dangling in [false, true] {
        for depth in 0..4 {
            let temp = TempRoot::new(&format!("marker-obstruction-{dangling}-{depth}"));
            DurableAssetAssociationCatalog::new(temp.path.clone()).link(&workspace(), association('a', "A")).unwrap();
            let leaf = marker_path(&temp);
            let target = match depth {
                0 => temp.path.join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT),
                1 => leaf.parent().unwrap().parent().unwrap().to_path_buf(),
                2 => leaf.parent().unwrap().to_path_buf(),
                _ => leaf,
            };
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            if dangling { symlink(temp.path.join("missing-marker"), &target).unwrap(); }
            else { fs::write(&target, b"existing-obstruction").unwrap(); }
            let error = LocalCurrentDocumentAttachmentProjection::new(temp.path.clone())
                .replace_current_document_attachments(request(2, vec![reference('b', "B")])).err();
            assert_eq!(error, Some(CurrentDocumentAttachmentProjectionError::CorruptedProjection), "dangling={dangling}, depth={depth}");
            assert_associations(&temp, &[('a', "A")]);
            if dangling {
                assert!(fs::symlink_metadata(target).unwrap().file_type().is_symlink());
                assert!(!temp.path.join("missing-marker").exists());
            } else { assert_eq!(fs::read(target).unwrap(), b"existing-obstruction"); }
        }
    }
}

fn request(
    revision: u64,
    references: Vec<AssetReference>,
) -> CurrentDocumentAttachmentProjectionRequest {
    CurrentDocumentAttachmentProjectionRequest::new(
        workspace(),
        document(),
        DocumentRevisionNumber::new(revision).unwrap(),
        references,
    )
    .unwrap()
}

fn assert_associations(temp: &TempRoot, expected: &[(char, &str)]) {
    let associations = DurableAssetAssociationCatalog::new(temp.path.clone())
        .list_assets(&workspace(), &document(), 500)
        .expect("list associations");
    let actual = associations
        .iter()
        .map(|association| {
            (
                association.asset_id().as_str().to_string(),
                association.label().to_string(),
            )
        })
        .collect::<Vec<_>>();
    let expected = expected
        .iter()
        .map(|(asset, label)| (asset_id(*asset).as_str().to_string(), (*label).to_string()))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

fn association(character: char, label: &str) -> AssetAssociation {
    AssetAssociation::new(asset_id(character), document(), label).unwrap()
}

fn reference(character: char, label: &str) -> AssetReference {
    AssetReference::new(asset_id(character), label).unwrap()
}

fn asset_id(character: char) -> AssetId {
    AssetId::from_sha256_hex(&std::iter::repeat_n(character, 64).collect::<String>()).unwrap()
}

fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}

fn document() -> DocumentId {
    DocumentId::new("doc-1").unwrap()
}

fn marker_path(temp: &TempRoot) -> PathBuf {
    temp.path
        .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT)
        .join(hex("workspace-1"))
        .join(hex("doc-1"))
        .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE)
}

fn association_asset_root(temp: &TempRoot, character: char) -> PathBuf {
    temp.path
        .join("assets/associations")
        .join(hex("workspace-1"))
        .join("by-asset")
        .join(asset_id(character).as_str())
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-current-attachment-projection-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.path);
    }
}

fn remove_dir_all(path: &Path) -> std::io::Result<()> {
    fs::remove_dir_all(path)
}
