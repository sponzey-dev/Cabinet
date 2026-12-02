//! Complete current-reference evidence for original deletion, never history or UI inference.
//! The caller holds the shared workspace claim across this snapshot and its mutation.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use cabinet_domain::asset::{AssetId, CurrentAssetReferenceCounts};
use cabinet_domain::canvas::CanvasNodeTarget;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_asset_reference_reader::{
    CurrentAssetReferenceReader, CurrentAssetReferenceReaderError as Error,
};
use cabinet_ports::current_document_projection_catalog::{
    CurrentDocumentProjectionCatalog, CurrentDocumentProjectionCatalogError,
};
use cabinet_ports::current_document_revision_projection::CurrentDocumentRevisionProjectionError;
use cabinet_ports::document_repository::DocumentRepositoryError;

use crate::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use crate::durable_canvas_repository::DurableCanvasRepository;
use crate::local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT;
use crate::local_current_document_attachment_projection::{
    LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT, MAX_CURRENT_ATTACHMENT_MARKER_BYTES,
    decode_ready_current_references,
};
use crate::local_current_document_projection_catalog::{
    LocalCurrentDocumentProjectionCatalog, decode_document_segment,
};
use crate::local_current_document_revision_projection::{
    LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT, MAX_CURRENT_PROJECTION_IDENTITY_BYTES, decode_current_projection_revision,
};
use crate::local_current_document_version_pointer::MAX_CURRENT_POINTER_RECORD_BYTES;
use crate::local_document_repository::validate_current_metadata_identity;
use crate::local_reference_snapshot_io::{
    read_bounded_text, validate_directories, validate_regular_file,
};

/// Safety limits produce an error, never a truncated destructive-guard snapshot.
/// These are synchronous query bounds, not product document or Canvas capacity promises.
#[derive(Clone, Copy, Debug)]
pub struct LocalCurrentAssetReferenceReadLimits {
    documents: usize,
    canvases: usize,
    associations: usize,
}
impl LocalCurrentAssetReferenceReadLimits {
    /// Rejects zero or values above the bounded local query envelope.
    pub fn new(documents: usize, canvases: usize, associations: usize) -> Result<Self, Error> {
        if documents == 0
            || documents > 10_000
            || canvases == 0
            || canvases > 1_000
            || associations == 0
            || associations > 50_000
        {
            return Err(Error::LimitExceeded);
        }
        Ok(Self {
            documents,
            canvases,
            associations,
        })
    }
}
impl Default for LocalCurrentAssetReferenceReadLimits {
    fn default() -> Self {
        Self {
            documents: 10_000,
            canvases: 1_000,
            associations: 50_000,
        }
    }
}

/// Read-only bootstrap-root adapter; current catalog, revision/attachment projections and
/// associations must agree. Archived canvases retain their current attachment-node references.
pub struct LocalCurrentAssetReferenceReader {
    root: PathBuf,
    limits: LocalCurrentAssetReferenceReadLimits,
}
impl LocalCurrentAssetReferenceReader {
    pub fn new(root: PathBuf) -> Self {
        Self::with_limits(root, LocalCurrentAssetReferenceReadLimits::default())
    }
    /// Receives validated query limits from composition; it performs no I/O on construction.
    pub fn with_limits(root: PathBuf, limits: LocalCurrentAssetReferenceReadLimits) -> Self {
        Self { root, limits }
    }
}

impl CurrentAssetReferenceReader for LocalCurrentAssetReferenceReader {
    fn read_current_reference_counts(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<CurrentAssetReferenceCounts, Error> {
        let document_root = self
            .root
            .join("authoring-current")
            .join(segment(workspace.as_str()))
            .join("documents/by-id");
        for root in [
            document_root.clone(),
            self.root
                .join(LOCAL_DOCUMENT_POINTER_ROOT)
                .join(hex(workspace.as_str())),
            self.root
                .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT)
                .join(hex(workspace.as_str())),
            self.root
                .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT)
                .join(hex(workspace.as_str())),
            self.root
                .join("assets/associations")
                .join(hex(workspace.as_str()))
                .join("by-asset"),
            self.root.join("canvases").join(hex(workspace.as_str())),
        ] {
            validate_directories(&self.root, &root)?;
        }
        // Bound and validate the exact current pointer files before the catalog opens them.
        // Pointer-only documents remain excluded because enumeration starts at current storage.
        let entries = match fs::read_dir(&document_root) {
            Ok(entries) => Some(entries),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(_) => return Err(Error::StorageUnavailable),
        };
        if let Some(entries) = entries {
            for (index, entry) in entries.enumerate() {
                if index >= self.limits.documents {
                    return Err(Error::LimitExceeded);
                }
                let entry = entry.map_err(|_| Error::StorageUnavailable)?;
                validate_directories(&self.root, &entry.path())?;
                let name = entry
                    .file_name()
                    .into_string()
                    .map_err(|_| Error::CorruptedSource)?;
                let id = decode_document_segment(&name).map_err(|_| Error::CorruptedSource)?;
                if segment(&id) != name {
                    return Err(Error::CorruptedSource);
                }
                let pointer = self
                    .root
                    .join(LOCAL_DOCUMENT_POINTER_ROOT)
                    .join(hex(workspace.as_str()))
                    .join(hex(&id))
                    .join("current.pointer");
                validate_directories(&self.root, pointer.parent().ok_or(Error::CorruptedSource)?)?;
                read_bounded_text(&pointer, 4096, Error::ProjectionNotReady)?;
            }
        }
        let identities = LocalCurrentDocumentProjectionCatalog::new(self.root.clone())
            .list_current_projection_identities(workspace, self.limits.documents)
            .map_err(|error| match error {
                CurrentDocumentProjectionCatalogError::InvalidLimit
                | CurrentDocumentProjectionCatalogError::LimitExceeded => Error::LimitExceeded,
                CurrentDocumentProjectionCatalogError::StorageUnavailable => {
                    Error::StorageUnavailable
                }
                CurrentDocumentProjectionCatalogError::CorruptedRecord => Error::CorruptedSource,
            })?;
        let associations = DurableAssetAssociationCatalog::new(self.root.clone())
            .list_workspace_associations_complete(workspace, self.limits.associations)?;
        let mut by_document = BTreeMap::<String, Vec<_>>::new();
        for association in associations {
            by_document
                .entry(association.document_id().as_str().to_string())
                .or_default()
                .push(association);
        }
        let mut document_count = 0;
        for identity in identities {
            let document = identity.document_id();
            let path = document_root.join(segment(document.as_str()));
            validate_directories(&self.root, &path)?;
            let metadata = read_bounded_text(
                &path.join("metadata.txt"),
                16 * 1024,
                Error::CorruptedSource,
            )?;
            validate_regular_file(&path.join("body.md"), Error::CorruptedSource)?;
            validate_current_metadata_identity(&metadata, document).map_err(
                |error| match error {
                    DocumentRepositoryError::StorageUnavailable => Error::StorageUnavailable,
                    _ => Error::CorruptedSource,
                },
            )?;
            let pointer = self
                .root
                .join(LOCAL_DOCUMENT_POINTER_ROOT)
                .join(hex(workspace.as_str()))
                .join(hex(document.as_str()))
                .join("current.pointer");
            validate_directories(&self.root, pointer.parent().ok_or(Error::CorruptedSource)?)?;
            read_bounded_text(&pointer, MAX_CURRENT_POINTER_RECORD_BYTES, Error::ProjectionNotReady)?;
            let revision_path = self
                .root
                .join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT)
                .join(hex(workspace.as_str()))
                .join(hex(document.as_str()))
                .join("current.projection");
            validate_directories(
                &self.root,
                revision_path.parent().ok_or(Error::CorruptedSource)?,
            )?;
            let text = read_bounded_text(&revision_path, MAX_CURRENT_PROJECTION_IDENTITY_BYTES, Error::ProjectionNotReady)?;
            if text
                .lines()
                .next()
                .is_some_and(|line| line.starts_with("schema=") && line != "schema=1")
            {
                return Err(Error::UnsupportedSchema);
            }
            let revision = decode_current_projection_revision(&text, identity.version_id())
                .map_err(|error| match error {
                    CurrentDocumentRevisionProjectionError::StaleRevision
                    | CurrentDocumentRevisionProjectionError::RevisionConflict => {
                        Error::ProjectionNotReady
                    }
                    CurrentDocumentRevisionProjectionError::StorageUnavailable => {
                        Error::StorageUnavailable
                    }
                    CurrentDocumentRevisionProjectionError::CorruptedProjection => {
                        Error::CorruptedSource
                    }
                })?;
            let marker = self
                .root
                .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT)
                .join(hex(workspace.as_str()))
                .join(hex(document.as_str()))
                .join("current.json");
            validate_directories(&self.root, marker.parent().ok_or(Error::CorruptedSource)?)?;
            let references = decode_ready_current_references(
                &read_bounded_text(&marker, MAX_CURRENT_ATTACHMENT_MARKER_BYTES as u64, Error::ProjectionNotReady)?,
                revision,
            )?;
            let actual = by_document.remove(document.as_str()).unwrap_or_default();
            if actual.len() != references.len()
                || actual.iter().zip(&references).any(|(actual, expected)| {
                    actual.asset_id() != expected.asset_id() || actual.label() != expected.label()
                })
            {
                return Err(Error::ProjectionNotReady);
            }
            if references
                .iter()
                .any(|reference| reference.asset_id() == asset)
            {
                document_count += 1;
            }
        }
        let canvases = DurableCanvasRepository::new(self.root.clone());
        let records =
            canvases.current_records_for_reference_snapshot(workspace, self.limits.canvases)?;
        let mut canvas_count = 0;
        for record in records {
            canvas_count += record
                .canvas()
                .nodes()
                .iter()
                .filter(
                    |node| matches!(node.target(), CanvasNodeTarget::Attachment(id) if id == asset),
                )
                .count() as u64;
        }
        Ok(CurrentAssetReferenceCounts::new(
            document_count,
            canvas_count,
        ))
    }
}

fn hex(value: &str) -> String {
    value.bytes().map(|byte| format!("{byte:02x}")).collect()
}
fn segment(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
                (byte as char).to_string()
            } else {
                format!("~{byte:02x}")
            }
        })
        .collect()
}
