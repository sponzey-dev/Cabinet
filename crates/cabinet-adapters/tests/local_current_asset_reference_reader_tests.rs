use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::durable_canvas_repository::DurableCanvasRepository;
use cabinet_adapters::local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT;
use cabinet_adapters::local_current_asset_reference_reader::{
    LocalCurrentAssetReferenceReadLimits, LocalCurrentAssetReferenceReader,
};
use cabinet_adapters::local_current_document_attachment_projection::LocalCurrentDocumentAttachmentProjection;
use cabinet_adapters::local_current_document_revision_projection::LocalCurrentDocumentRevisionProjectionWriter;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::asset::{
    AssetAssociation, AssetId, AssetReference, CurrentAssetReferenceCounts,
};
use cabinet_domain::canvas::{
    Canvas, CanvasId, CanvasLifecycleState, CanvasNode, CanvasNodeId, CanvasNodeTarget,
    CanvasPosition,
};
use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
};
use cabinet_domain::version::{CurrentDocumentSnapshot, DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::canvas_repository::{CanvasRecord, CanvasRepository};
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError as Error,
};
use cabinet_ports::current_document_attachment_projection::{
    CurrentDocumentAttachmentProjectionRequest, CurrentDocumentAttachmentProjectionWriter,
};
use cabinet_ports::current_document_revision_projection::{
    CurrentDocumentRevisionProjection, CurrentDocumentRevisionProjectionWriter,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::CurrentDocumentRecord;
use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;

#[test]
fn current_documents_and_archived_canvas_count_but_other_workspace_and_history_do_not() {
    let root = TempRoot::new();
    document(&root.0, "w", "d1", 1, &['a']);
    document(&root.0, "w", "d2", 1, &['a', 'b']);
    document(&root.0, "other", "d3", 1, &['a']);
    canvas(
        &root.0,
        "w",
        "c1",
        CanvasLifecycleState::Archived,
        &['a', 'a'],
    );
    canvas(&root.0, "other", "c2", CanvasLifecycleState::Saved, &['a']);
    fs::create_dir_all(root.0.join("versions")).unwrap();
    fs::write(
        root.0.join("versions/history-only"),
        b"history must not be scanned",
    )
    .unwrap();
    assert_eq!(
        query(&root.0, "w", 'a'),
        Ok(CurrentAssetReferenceCounts::new(2, 2))
    );
    assert_eq!(
        query(&root.0, "w", 'b'),
        Ok(CurrentAssetReferenceCounts::new(1, 0))
    );
    assert_eq!(
        query(&root.0, "w", 'c'),
        Ok(CurrentAssetReferenceCounts::new(0, 0))
    );
}

#[test]
fn empty_workspace_and_deleted_current_with_remaining_pointer_marker_association_are_not_current() {
    let root = TempRoot::new();
    assert_eq!(
        query(&root.0, "w", 'a'),
        Ok(CurrentAssetReferenceCounts::new(0, 0))
    );
    document(&root.0, "w", "d", 1, &['a']);
    fs::remove_dir_all(root.0.join("authoring-current/w/documents/by-id/d")).unwrap();
    assert_eq!(
        query(&root.0, "w", 'a'),
        Ok(CurrentAssetReferenceCounts::new(0, 0))
    );
}

#[test]
fn missing_applying_or_stale_attachment_marker_never_means_zero() {
    for mode in ["missing", "applying", "stale"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 2, &[]);
        let path = marker(&root.0, "w", "d");
        if mode == "missing" {
            fs::remove_file(path).unwrap();
        } else {
            let mut value: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            if mode == "applying" {
                value["state"] = "applying".into();
            } else {
                value["revision_number"] = 1.into();
            }
            fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
        }
        assert_eq!(
            query(&root.0, "w", 'a'),
            Err(Error::ProjectionNotReady),
            "{mode}"
        );
    }
}

#[test]
fn stale_or_missing_revision_identity_never_means_zero() {
    for mode in ["missing", "stale"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &[]);
        if mode == "missing" {
            fs::remove_file(identity(&root.0, "w", "d")).unwrap();
        } else {
            LocalCurrentDocumentVersionPointer::new(root.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .compare_and_set_current_version(
                    &workspace("w"),
                    &DocumentId::new("d").unwrap(),
                    Some(&version(1)),
                    version(2),
                )
                .unwrap();
        }
        assert_eq!(query(&root.0, "w", 'a'), Err(Error::ProjectionNotReady));
    }
}

#[test]
fn association_missing_extra_or_relabelled_is_not_a_complete_ready_snapshot() {
    for mode in ["missing", "extra", "relabel"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &['a']);
        let mut catalog = DurableAssetAssociationCatalog::new(root.0.clone());
        if mode != "extra" {
            catalog
                .unlink(&workspace("w"), &asset('a'), &DocumentId::new("d").unwrap())
                .unwrap();
        }
        if mode != "missing" {
            catalog
                .link(
                    &workspace("w"),
                    AssetAssociation::new(
                        asset(if mode == "extra" { 'b' } else { 'a' }),
                        DocumentId::new("d").unwrap(),
                        "changed",
                    )
                    .unwrap(),
                )
                .unwrap();
        }
        assert_eq!(query(&root.0, "w", 'c'), Err(Error::ProjectionNotReady));
    }
}

#[test]
fn unsupported_schema_and_corruption_are_typed_errors() {
    for mode in ["schema", "corrupt", "duplicate"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &['a']);
        let path = marker(&root.0, "w", "d");
        if mode == "corrupt" {
            fs::write(path, b"invalid").unwrap();
        } else {
            let mut value: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            if mode == "schema" {
                value["schema_version"] = 999.into();
            } else {
                let entry = value["references"][0].clone();
                value["references"].as_array_mut().unwrap().push(entry);
            }
            fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
        }
        assert_eq!(
            query(&root.0, "w", 'a'),
            Err(if mode == "schema" {
                Error::UnsupportedSchema
            } else {
                Error::CorruptedSource
            })
        );
    }
}

#[test]
fn document_canvas_and_association_limits_return_no_partial_snapshot() {
    for boundary in ["documents", "canvases", "associations"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d1", 1, &['a', 'b']);
        document(&root.0, "w", "d2", 1, &[]);
        canvas(&root.0, "w", "c1", CanvasLifecycleState::Saved, &[]);
        canvas(&root.0, "w", "c2", CanvasLifecycleState::Archived, &[]);
        let limits = LocalCurrentAssetReferenceReadLimits::new(
            if boundary == "documents" { 1 } else { 2 },
            if boundary == "canvases" { 1 } else { 2 },
            if boundary == "associations" { 1 } else { 2 },
        )
        .unwrap();
        let reader = LocalCurrentAssetReferenceReader::with_limits(root.0.clone(), limits);
        let claim = LocalWorkspaceMutationClaim::new(root.0.clone());
        let _lease = claim.acquire(&workspace("w")).unwrap();
        assert_eq!(
            reader.read_current_reference_counts(&workspace("w"), &asset('c')),
            Err(Error::LimitExceeded),
            "{boundary}"
        );
    }
}

#[test]
fn missing_or_mismatched_current_metadata_and_corrupt_canvas_are_fail_closed() {
    for mode in ["missing", "mismatch", "canvas"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &[]);
        if mode == "canvas" {
            canvas(&root.0, "w", "c", CanvasLifecycleState::Archived, &['a']);
            fs::write(
                root.0
                    .join(format!("canvases/{}/{}/current.canvas", hex("w"), hex("c"))),
                b"corrupt",
            )
            .unwrap();
        } else {
            let path = root
                .0
                .join("authoring-current/w/documents/by-id/d/metadata.txt");
            if mode == "missing" {
                fs::remove_file(path).unwrap();
            } else {
                let text = fs::read_to_string(&path)
                    .unwrap()
                    .replace("id=d\n", "id=wrong\n");
                fs::write(path, text).unwrap();
            }
        }
        assert_eq!(
            query(&root.0, "w", 'a'),
            Err(Error::CorruptedSource),
            "{mode}"
        );
    }
}

#[test]
fn current_query_does_not_read_body_or_history_and_is_workspace_scoped() {
    let root = TempRoot::new();
    document(&root.0, "w", "d", 1, &['a']);
    fs::write(
        root.0.join("authoring-current/w/documents/by-id/d/body.md"),
        [0xff, 0xfe],
    )
    .unwrap();
    fs::create_dir_all(root.0.join(format!("canvases/{}", hex("other")))).unwrap();
    fs::write(
        root.0.join(format!("canvases/{}/invalid", hex("other"))),
        b"unrelated corruption",
    )
    .unwrap();
    assert_eq!(
        query(&root.0, "w", 'a'),
        Ok(CurrentAssetReferenceCounts::new(1, 0))
    );
}

#[cfg(unix)]
#[test]
fn redirected_authority_and_dangling_association_are_not_treated_as_empty() {
    use std::os::unix::fs::symlink;
    for mode in ["root", "association"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &[]);
        if mode == "root" {
            fs::rename(root.0.join("authoring-current"), root.0.join("redirected")).unwrap();
            symlink(root.0.join("redirected"), root.0.join("authoring-current")).unwrap();
        } else {
            let path = root.0.join(format!(
                "assets/associations/{}/by-asset/{}",
                hex("w"),
                asset('a').as_str()
            ));
            fs::create_dir_all(&path).unwrap();
            symlink(
                root.0.join("missing"),
                path.join(format!("{}.link", hex("d"))),
            )
            .unwrap();
        }
        assert_eq!(query(&root.0, "w", 'a'), Err(Error::CorruptedSource));
    }
}

#[test]
fn unknown_or_corrupt_association_and_path_identity_mismatch_fail_closed() {
    for mode in ["schema", "corrupt", "identity"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &['a']);
        let path = root.0.join(format!(
            "assets/associations/{}/by-asset/{}/{}.link",
            hex("w"),
            asset('a').as_str(),
            hex("d")
        ));
        if mode == "schema" {
            let text = fs::read_to_string(&path)
                .unwrap()
                .replace("schema\t1", "schema\t999");
            fs::write(&path, text).unwrap();
        } else if mode == "corrupt" {
            fs::write(&path, b"corrupt").unwrap();
        } else {
            let different = root.0.join(format!(
                "assets/associations/{}/by-asset/{}/{}.link",
                hex("w"),
                asset('b').as_str(),
                hex("d")
            ));
            fs::create_dir_all(different.parent().unwrap()).unwrap();
            fs::copy(path, different).unwrap();
        }
        assert_eq!(
            query(&root.0, "w", 'c'),
            Err(if mode == "schema" {
                Error::UnsupportedSchema
            } else {
                Error::CorruptedSource
            })
        );
    }
}

#[test]
fn canvas_reads_exact_current_revision_excludes_old_nodes_and_rejects_wrong_revision_file() {
    let root = TempRoot::new();
    canvas(&root.0, "w", "c", CanvasLifecycleState::Saved, &['a']);
    let mut repository = DurableCanvasRepository::new(root.0.clone());
    let id = CanvasId::new("c").unwrap();
    let record = repository
        .get_canvas(&workspace("w"), &id)
        .unwrap()
        .unwrap();
    let next = record
        .next(Canvas::new(id.clone(), vec![], vec![], CanvasLifecycleState::Updated).unwrap())
        .unwrap();
    repository
        .replace_canvas(&workspace("w"), record.revision(), next)
        .unwrap();
    assert_eq!(
        query(&root.0, "w", 'a'),
        Ok(CurrentAssetReferenceCounts::new(0, 0))
    );
    let revisions = root
        .0
        .join(format!("canvases/{}/{}/revisions", hex("w"), hex("c")));
    fs::copy(
        revisions.join("00000000000000000001.canvas"),
        revisions.join("00000000000000000002.canvas"),
    )
    .unwrap();
    assert_eq!(query(&root.0, "w", 'a'), Err(Error::CorruptedSource));
}

#[test]
fn oversize_marker_metadata_pointer_and_canvas_are_bounded_before_decode() {
    for boundary in ["marker", "metadata", "pointer", "canvas"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &[]);
        let (path, limit) = match boundary {
            "marker" => (marker(&root.0, "w", "d"), 1024 * 1024),
            "metadata" => (
                root.0
                    .join("authoring-current/w/documents/by-id/d/metadata.txt"),
                16 * 1024,
            ),
            "pointer" => (
                root.0
                    .join(LOCAL_DOCUMENT_POINTER_ROOT)
                    .join(hex("w"))
                    .join(hex("d"))
                    .join("current.pointer"),
                4096,
            ),
            _ => {
                canvas(&root.0, "w", "c", CanvasLifecycleState::Saved, &[]);
                (
                    root.0
                        .join(format!("canvases/{}/{}/current.canvas", hex("w"), hex("c"))),
                    16 * 1024 * 1024,
                )
            }
        };
        fs::write(path, vec![b' '; limit + 1]).unwrap();
        assert_eq!(
            query(&root.0, "w", 'a'),
            Err(Error::LimitExceeded),
            "{boundary}"
        );
    }
}

#[test]
fn invalid_limits_duplicate_metadata_and_unknown_revision_schema_are_rejected() {
    assert!(LocalCurrentAssetReferenceReadLimits::new(0, 1, 1).is_err());
    assert!(LocalCurrentAssetReferenceReadLimits::new(10_001, 1, 1).is_err());
    for mode in ["metadata", "revision"] {
        let root = TempRoot::new();
        document(&root.0, "w", "d", 1, &[]);
        if mode == "metadata" {
            let path = root
                .0
                .join("authoring-current/w/documents/by-id/d/metadata.txt");
            let mut text = fs::read_to_string(&path).unwrap();
            text.push_str("id=d\n");
            fs::write(path, text).unwrap();
        } else {
            let path = identity(&root.0, "w", "d");
            let text = fs::read_to_string(&path)
                .unwrap()
                .replace("schema=1", "schema=999");
            fs::write(path, text).unwrap();
        }
        assert_eq!(
            query(&root.0, "w", 'a'),
            Err(if mode == "metadata" {
                Error::CorruptedSource
            } else {
                Error::UnsupportedSchema
            })
        );
    }
}

#[test]
fn complete_reference_snapshot_performance() {
    let root = TempRoot::new();
    for i in 0..50 {
        document(&root.0, "w", &format!("d-{i}"), 1, &['a']);
    }
    for i in 0..5 {
        canvas(
            &root.0,
            "w",
            &format!("c-{i}"),
            CanvasLifecycleState::Archived,
            &['a'],
        );
    }
    let claim = LocalWorkspaceMutationClaim::new(root.0.clone());
    let _lease = claim.acquire(&workspace("w")).unwrap();
    let reader = LocalCurrentAssetReferenceReader::new(root.0.clone());
    let mut samples = Vec::new();
    for i in 0..25 {
        let start = std::time::Instant::now();
        assert_eq!(
            reader.read_current_reference_counts(&workspace("w"), &asset('a')),
            Ok(CurrentAssetReferenceCounts::new(50, 5))
        );
        if i >= 5 {
            samples.push(start.elapsed());
        }
    }
    samples.sort();
    let p95 = samples[18];
    eprintln!(
        "current_reference_snapshot documents=50 associations=50 canvases=5 warmups=5 samples=20 p95_ms={:.3}",
        p95.as_secs_f64() * 1000.0
    );
    assert!(p95 <= std::time::Duration::from_millis(300));
}

fn query(root: &Path, w: &str, a: char) -> Result<CurrentAssetReferenceCounts, Error> {
    let claim = LocalWorkspaceMutationClaim::new(root.to_path_buf());
    let _lease = claim.acquire(&workspace(w)).unwrap();
    LocalCurrentAssetReferenceReader::new(root.to_path_buf())
        .read_current_reference_counts(&workspace(w), &asset(a))
}
fn document(root: &Path, w: &str, d: &str, r: u64, assets: &[char]) {
    let document = DocumentId::new(d).unwrap();
    let policy = DocumentBodyPolicy::new(1024).unwrap();
    let body = DocumentBody::new("Title\nbody", policy).unwrap();
    let metadata = DocumentMetadata::new(
        document.clone(),
        DocumentTitle::new("Title").unwrap(),
        DocumentPath::new(&format!("{d}.md")).unwrap(),
    )
    .unwrap();
    let record = CurrentDocumentRecord::new(
        metadata,
        CurrentDocumentSnapshot::new(document.clone(), body),
    )
    .unwrap();
    LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(&workspace(w), &document, None, version(r))
        .unwrap();
    LocalCurrentDocumentRevisionProjectionWriter::new(root.to_path_buf(), policy)
        .write_current_projection(
            &workspace(w),
            CurrentDocumentRevisionProjection::new(
                record,
                version(r),
                DocumentRevisionNumber::new(r).unwrap(),
            ),
        )
        .unwrap();
    LocalCurrentDocumentAttachmentProjection::new(root.to_path_buf())
        .replace_current_document_attachments(
            CurrentDocumentAttachmentProjectionRequest::new(
                workspace(w),
                document,
                DocumentRevisionNumber::new(r).unwrap(),
                assets
                    .iter()
                    .map(|a| AssetReference::new(asset(*a), "label").unwrap())
                    .collect(),
            )
            .unwrap(),
        )
        .unwrap();
}
fn canvas(root: &Path, w: &str, id: &str, state: CanvasLifecycleState, assets: &[char]) {
    let nodes = assets
        .iter()
        .enumerate()
        .map(|(i, a)| {
            CanvasNode::new(
                CanvasNodeId::new(&format!("node-{i}")).unwrap(),
                CanvasNodeTarget::Attachment(asset(*a)),
                CanvasPosition::new(0, 0),
            )
            .unwrap()
        })
        .collect();
    let canvas = Canvas::new(CanvasId::new(id).unwrap(), nodes, vec![], state).unwrap();
    DurableCanvasRepository::new(root.to_path_buf())
        .create_canvas(&workspace(w), CanvasRecord::new(canvas).unwrap())
        .unwrap();
}
fn workspace(w: &str) -> WorkspaceId {
    WorkspaceId::new(w).unwrap()
}
fn version(r: u64) -> VersionId {
    VersionId::new(&format!("version-{r}")).unwrap()
}
fn asset(a: char) -> AssetId {
    AssetId::from_sha256_hex(&a.to_string().repeat(64)).unwrap()
}
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn marker(root: &Path, w: &str, d: &str) -> PathBuf {
    root.join(format!(
        "current-document-attachment-projections/{}/{}/current.json",
        hex(w),
        hex(d)
    ))
}
fn identity(root: &Path, w: &str, d: &str) -> PathBuf {
    root.join(format!(
        "current-document-revision-projections/{}/{}/current.projection",
        hex(w),
        hex(d)
    ))
}
struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "cabinet-current-refs-{}-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("unnamed"),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
