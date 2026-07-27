use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::document_repository::{
    CurrentDocumentPage, CurrentDocumentReader, DocumentRepositoryError,
};
use cabinet_ports::graph_projection::{
    GraphProjectionError, WorkspaceGraphProjectionPage, WorkspaceGraphProjectionReader,
};
use cabinet_ports::workspace_graph_snapshot::{
    WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError, WorkspaceGraphSnapshotPort,
    WorkspaceGraphSnapshotValidity,
};
use sha2::{Digest, Sha256};

pub trait WorkspaceGraphRevisionSource {
    fn current_revision(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<String, WorkspaceGraphSnapshotError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableWorkspaceGraphRevisionSource {
    document_root: PathBuf,
    relation_root: PathBuf,
}

impl DurableWorkspaceGraphRevisionSource {
    pub fn new(document_root: PathBuf, relation_root: PathBuf) -> Self {
        Self {
            document_root,
            relation_root,
        }
    }
}

impl WorkspaceGraphRevisionSource for DurableWorkspaceGraphRevisionSource {
    fn current_revision(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<String, WorkspaceGraphSnapshotError> {
        let mut digest = Sha256::new();
        hash_tree(
            &mut digest,
            "documents",
            &self
                .document_root
                .join(encode_path_segment(workspace_id.as_str()))
                .join("documents")
                .join("by-id"),
        )?;
        hash_tree(
            &mut digest,
            "relations",
            &self
                .relation_root
                .join("graph-projections")
                .join(hex_encode(workspace_id.as_str())),
        )?;
        hash_tree(
            &mut digest,
            "canvas-relations",
            &self
                .relation_root
                .join("canvas-graph-relations")
                .join(hex_encode(workspace_id.as_str())),
        )?;
        hash_tree(
            &mut digest,
            "current-versions",
            &self
                .relation_root
                .join("document-current-pointers")
                .join(hex_encode(workspace_id.as_str())),
        )?;
        Ok(hex_bytes(&digest.finalize()))
    }
}

#[derive(Debug, Clone)]
pub struct LocalWorkspaceGraphSnapshotAdapter<D, R, V> {
    documents: D,
    relations: R,
    revision_source: V,
}

impl<D, R, V> LocalWorkspaceGraphSnapshotAdapter<D, R, V> {
    pub const fn new(documents: D, relations: R, revision_source: V) -> Self {
        Self {
            documents,
            relations,
            revision_source,
        }
    }

    pub const fn documents(&self) -> &D {
        &self.documents
    }

    pub const fn relations(&self) -> &R {
        &self.relations
    }

    pub const fn revision_source(&self) -> &V {
        &self.revision_source
    }
}

impl<D: CurrentDocumentReader, R: WorkspaceGraphProjectionReader, V: WorkspaceGraphRevisionSource>
    WorkspaceGraphSnapshotPort for LocalWorkspaceGraphSnapshotAdapter<D, R, V>
{
    fn open_snapshot(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError> {
        let revision = self.revision_source.current_revision(workspace_id)?;
        WorkspaceGraphSnapshot::new(&revision, &revision)
    }

    fn list_current_documents(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CurrentDocumentPage, WorkspaceGraphSnapshotError> {
        self.ensure_current(workspace_id, snapshot)?;
        let page = self
            .documents
            .list_current_documents(workspace_id, cursor, limit)
            .map_err(map_document_error)?;
        self.ensure_current(workspace_id, snapshot)?;
        Ok(page)
    }

    fn list_graph_projections(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<WorkspaceGraphProjectionPage, WorkspaceGraphSnapshotError> {
        self.ensure_current(workspace_id, snapshot)?;
        let page = self
            .relations
            .list_workspace_projections(workspace_id, cursor, limit)
            .map_err(map_graph_error)?;
        self.ensure_current(workspace_id, snapshot)?;
        Ok(page)
    }

    fn verify_snapshot(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
    ) -> Result<WorkspaceGraphSnapshotValidity, WorkspaceGraphSnapshotError> {
        Ok(
            if self.revision_source.current_revision(workspace_id)? == snapshot.source_revision() {
                WorkspaceGraphSnapshotValidity::Current
            } else {
                WorkspaceGraphSnapshotValidity::Expired
            },
        )
    }
}

impl<D, R, V: WorkspaceGraphRevisionSource> LocalWorkspaceGraphSnapshotAdapter<D, R, V> {
    fn ensure_current(
        &self,
        workspace_id: &WorkspaceId,
        snapshot: &WorkspaceGraphSnapshot,
    ) -> Result<(), WorkspaceGraphSnapshotError> {
        if self.revision_source.current_revision(workspace_id)? != snapshot.source_revision() {
            return Err(WorkspaceGraphSnapshotError::SnapshotExpired);
        }
        Ok(())
    }
}

fn hash_tree(
    digest: &mut Sha256,
    label: &str,
    root: &Path,
) -> Result<(), WorkspaceGraphSnapshotError> {
    digest.update((label.len() as u64).to_le_bytes());
    digest.update(label.as_bytes());
    let mut files = Vec::new();
    collect_files(root, &mut files)?;
    files.sort();
    for path in files {
        let relative = path
            .strip_prefix(root)
            .map_err(|_| WorkspaceGraphSnapshotError::CorruptedSnapshot)?
            .to_string_lossy();
        let content =
            fs::read(&path).map_err(|_| WorkspaceGraphSnapshotError::StorageUnavailable)?;
        digest.update((relative.len() as u64).to_le_bytes());
        digest.update(relative.as_bytes());
        digest.update((content.len() as u64).to_le_bytes());
        digest.update(content);
    }
    Ok(())
}

fn collect_files(root: &Path, files: &mut Vec<PathBuf>) -> Result<(), WorkspaceGraphSnapshotError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(WorkspaceGraphSnapshotError::StorageUnavailable),
    };
    for entry in entries {
        let entry = entry.map_err(|_| WorkspaceGraphSnapshotError::StorageUnavailable)?;
        let file_type = entry
            .file_type()
            .map_err(|_| WorkspaceGraphSnapshotError::StorageUnavailable)?;
        if file_type.is_dir() {
            collect_files(&entry.path(), files)?;
        } else if file_type.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn map_document_error(error: DocumentRepositoryError) -> WorkspaceGraphSnapshotError {
    match error {
        DocumentRepositoryError::StorageUnavailable | DocumentRepositoryError::Conflict => {
            WorkspaceGraphSnapshotError::StorageUnavailable
        }
        DocumentRepositoryError::MismatchedDocumentIdentity
        | DocumentRepositoryError::CorruptedMetadata => {
            WorkspaceGraphSnapshotError::CorruptedSnapshot
        }
    }
}

fn map_graph_error(error: GraphProjectionError) -> WorkspaceGraphSnapshotError {
    match error {
        GraphProjectionError::InvalidInput => WorkspaceGraphSnapshotError::InvalidInput,
        GraphProjectionError::StorageUnavailable => WorkspaceGraphSnapshotError::StorageUnavailable,
        GraphProjectionError::CorruptedProjection => WorkspaceGraphSnapshotError::CorruptedSnapshot,
    }
}

fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            encoded.push(byte as char);
        } else {
            encoded.push('~');
            encoded.push_str(&format!("{byte:02x}"));
        }
    }
    encoded
}

fn hex_encode(value: &str) -> String {
    hex_bytes(value.as_bytes())
}

fn hex_bytes(value: &[u8]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}
