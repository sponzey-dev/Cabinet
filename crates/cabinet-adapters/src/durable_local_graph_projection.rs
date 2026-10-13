use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

use cabinet_domain::document::DocumentId;
use cabinet_domain::graph::{
    GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, GraphProjectionStatus, KnowledgeGraph,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::graph_projection::{
    GraphProjectionError, GraphProjectionRecord, GraphProjectionStore,
    WorkspaceGraphProjectionPage, WorkspaceGraphProjectionReader,
};

use crate::local_atomic_file::write_text_atomically;
use crate::local_reference_snapshot_io::validate_directories;

const SCHEMA_HEADER: &str = "schema\t1";

#[derive(Debug, Clone)]
pub struct DurableLocalGraphProjectionStore {
    root: PathBuf,
    cache: Arc<RwLock<HashMap<(String, String), CachedProjection>>>,
}

#[derive(Debug, Clone)]
struct CachedProjection {
    stamp: FileStamp,
    record: GraphProjectionRecord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    length: u64,
    modified: Option<SystemTime>,
}

impl WorkspaceGraphProjectionReader for DurableLocalGraphProjectionStore {
    fn list_workspace_projections(
        &self,
        workspace_id: &WorkspaceId,
        after_center_id: Option<&str>,
        limit: usize,
    ) -> Result<WorkspaceGraphProjectionPage, GraphProjectionError> {
        if limit == 0 {
            return Err(GraphProjectionError::InvalidInput);
        }
        let root = self
            .root
            .join("graph-projections")
            .join(hex_encode(workspace_id.as_str()));
        self.validate_owned_directory(&root)?;
        let entries = match fs::read_dir(&root) {
            Ok(value) => value,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(WorkspaceGraphProjectionPage::new(vec![], None));
            }
            Err(_) => return Err(GraphProjectionError::StorageUnavailable),
        };
        let mut paths = entries
            .map(|entry| {
                entry
                    .map(|value| value.path())
                    .map_err(|_| GraphProjectionError::StorageUnavailable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut records = Vec::new();
        let mut has_more = false;
        for path in paths {
            if path.extension().and_then(|value| value.to_str()) != Some("snapshot") {
                continue;
            }
            let center_id = path
                .file_stem()
                .and_then(|value| value.to_str())
                .ok_or(GraphProjectionError::CorruptedProjection)
                .and_then(hex_decode)?;
            if after_center_id.is_some_and(|cursor| center_id.as_str() <= cursor) {
                continue;
            }
            if records.len() == limit {
                has_more = true;
                break;
            }
            records.push(self.read_cached_projection(workspace_id, &center_id, &path)?);
        }
        let next_cursor = has_more.then(|| {
            records
                .last()
                .expect("bounded page has record")
                .graph()
                .center_document_id()
                .as_str()
                .to_string()
        });
        Ok(WorkspaceGraphProjectionPage::new(records, next_cursor))
    }
}

impl DurableLocalGraphProjectionStore {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn validate_owned_directory(&self, path: &std::path::Path) -> Result<(), GraphProjectionError> {
        validate_directories(&self.root, path).map_err(|error| match error {
            cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::CorruptedSource => GraphProjectionError::CorruptedProjection,
            _ => GraphProjectionError::StorageUnavailable,
        })
    }

    fn plain_projection_metadata(&self, path: &std::path::Path) -> Result<Option<fs::Metadata>, GraphProjectionError> {
        self.validate_owned_directory(path.parent().ok_or(GraphProjectionError::CorruptedProjection)?)?;
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(Some(metadata)),
            Ok(_) => Err(GraphProjectionError::CorruptedProjection),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(GraphProjectionError::StorageUnavailable),
        }
    }

    fn projection_path(
        &self,
        workspace_id: &WorkspaceId,
        center_document_id: &DocumentId,
    ) -> PathBuf {
        self.root
            .join("graph-projections")
            .join(hex_encode(workspace_id.as_str()))
            .join(format!(
                "{}.snapshot",
                hex_encode(center_document_id.as_str())
            ))
    }

    fn read_cached_projection(
        &self,
        workspace_id: &WorkspaceId,
        center_id: &str,
        path: &PathBuf,
    ) -> Result<GraphProjectionRecord, GraphProjectionError> {
        // Validate before cache lookup too: the same stamp can belong to a redirected leaf.
        let metadata = self.plain_projection_metadata(path)?.ok_or(GraphProjectionError::StorageUnavailable)?;
        let stamp = FileStamp {
            length: metadata.len(),
            modified: metadata.modified().ok(),
        };
        let key = (workspace_id.as_str().to_string(), center_id.to_string());
        if let Some(record) = self
            .cache
            .read()
            .map_err(|_| GraphProjectionError::StorageUnavailable)?
            .get(&key)
            .filter(|entry| entry.stamp == stamp)
            .map(|entry| entry.record.clone())
        {
            return Ok(record);
        }
        let text =
            fs::read_to_string(path).map_err(|_| GraphProjectionError::StorageUnavailable)?;
        let record = decode_record(&text)?;
        if record.graph().center_document_id().as_str() != center_id {
            return Err(GraphProjectionError::CorruptedProjection);
        }
        self.cache
            .write()
            .map_err(|_| GraphProjectionError::StorageUnavailable)?
            .insert(
                key,
                CachedProjection {
                    stamp,
                    record: record.clone(),
                },
            );
        Ok(record)
    }

    fn replace_with_completion(
        &mut self,
        workspace_id: &WorkspaceId,
        record: GraphProjectionRecord,
        complete: impl FnOnce(&Self, &std::path::Path) -> Result<(), GraphProjectionError>,
    ) -> Result<(), GraphProjectionError> {
        let path = self.projection_path(workspace_id, record.graph().center_document_id());
        self.plain_projection_metadata(&path)?;
        let center_document_id = record.graph().center_document_id().clone();
        let result = write_text_atomically(&path, encode_record(&record))
            .map(|_| ())
            .map_err(|_| GraphProjectionError::StorageUnavailable);
        if result.is_ok() {
            self.invalidate(workspace_id, &center_document_id);
        }
        result?;
        complete(self, &path)?;
        self.plain_projection_metadata(&path)?.ok_or(GraphProjectionError::CorruptedProjection)?;
        let text = fs::read_to_string(&path).map_err(|_| GraphProjectionError::StorageUnavailable)?;
        if decode_record(&text)? != record { return Err(GraphProjectionError::CorruptedProjection); }
        Ok(())
    }

    fn delete_with_completion(
        &mut self,
        workspace_id: &WorkspaceId,
        center_document_id: &DocumentId,
        complete: impl FnOnce(&Self, &std::path::Path) -> Result<(), GraphProjectionError>,
    ) -> Result<(), GraphProjectionError> {
        let path = self.projection_path(workspace_id, center_document_id);
        self.plain_projection_metadata(&path)?;
        let result = match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(GraphProjectionError::StorageUnavailable),
        };
        if result.is_ok() {
            self.invalidate(workspace_id, center_document_id);
        }
        result?;
        complete(self, &path)?;
        if self.plain_projection_metadata(&path)?.is_some() { return Err(GraphProjectionError::CorruptedProjection); }
        Ok(())
    }

    fn complete_owned_publication(&self, path: &std::path::Path) -> Result<(), GraphProjectionError> {
        let parent = path.parent().ok_or(GraphProjectionError::CorruptedProjection)?;
        self.validate_owned_directory(parent)?;
        let mut directory = parent;
        let mut files = Vec::new();
        loop {
            if directory.strip_prefix(&self.root).is_err() { return Err(GraphProjectionError::CorruptedProjection); }
            self.validate_owned_directory(directory)?;
            match fs::symlink_metadata(directory) {
                Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {
                    let file = fs::File::open(directory).map_err(|_| GraphProjectionError::StorageUnavailable)?;
                    if !file.metadata().map_err(|_| GraphProjectionError::StorageUnavailable)?.is_dir() {
                        return Err(GraphProjectionError::CorruptedProjection);
                    }
                    files.push(file);
                }
                Ok(_) => return Err(GraphProjectionError::CorruptedProjection),
                Err(error) if error.kind() == ErrorKind::NotFound => (),
                Err(_) => return Err(GraphProjectionError::StorageUnavailable),
            }
            if directory == self.root { break; }
            directory = directory.parent().ok_or(GraphProjectionError::CorruptedProjection)?;
        }
        // Missing-delete retries sync the nearest existing owned ancestor, never create dirs.
        if files.is_empty() { return Err(GraphProjectionError::StorageUnavailable); }
        #[cfg(target_os = "macos")]
        crate::local_atomic_file::sync_publication_directory_chain(&files).map_err(|_| GraphProjectionError::StorageUnavailable)?;
        #[cfg(not(target_os = "macos"))]
        for file in &files { file.sync_all().map_err(|_| GraphProjectionError::StorageUnavailable)?; }
        self.validate_owned_directory(parent)
    }

    fn invalidate(&self, workspace_id: &WorkspaceId, center_document_id: &DocumentId) {
        if let Ok(mut cache) = self.cache.write() {
            cache.remove(&(
                workspace_id.as_str().to_string(),
                center_document_id.as_str().to_string(),
            ));
        }
    }
}

impl GraphProjectionStore for DurableLocalGraphProjectionStore {
    fn replace_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        record: GraphProjectionRecord,
    ) -> Result<(), GraphProjectionError> {
        self.replace_with_completion(workspace_id, record, |store, path| store.complete_owned_publication(path))
    }

    fn delete_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        center_document_id: &DocumentId,
    ) -> Result<(), GraphProjectionError> {
        self.delete_with_completion(workspace_id, center_document_id, |store, path| store.complete_owned_publication(path))
    }

    fn get_projection(
        &self,
        workspace_id: &WorkspaceId,
        center_document_id: &DocumentId,
    ) -> Result<Option<GraphProjectionRecord>, GraphProjectionError> {
        let path = self.projection_path(workspace_id, center_document_id);
        match self.plain_projection_metadata(&path)? {
            Some(_) => self
                .read_cached_projection(workspace_id, center_document_id.as_str(), &path)
                .map(Some),
            None => Ok(None),
        }
    }
}

fn encode_record(record: &GraphProjectionRecord) -> String {
    let graph = record.graph();
    let mut payload = vec![
        format!("revision\t{}", hex_encode(record.freshness_revision())),
        format!(
            "center\t{}",
            hex_encode(graph.center_document_id().as_str())
        ),
        format!("status\t{}", encode_status(graph.status())),
    ];
    payload.extend(graph.nodes().iter().map(|node| {
        format!(
            "node\t{}\t{}",
            encode_node_kind(node.kind()),
            hex_encode(node.id())
        )
    }));
    payload.extend(graph.edges().iter().map(|edge| {
        format!(
            "edge\t{}\t{}\t{}\t{}",
            encode_edge_kind(edge.kind()),
            hex_encode(edge.id()),
            hex_encode(edge.source_id()),
            hex_encode(edge.target_id())
        )
    }));
    let payload = format!("{}\n", payload.join("\n"));
    format!(
        "{SCHEMA_HEADER}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}

fn decode_record(text: &str) -> Result<GraphProjectionRecord, GraphProjectionError> {
    let mut lines = text.lines();
    if lines.next() != Some(SCHEMA_HEADER) {
        return Err(GraphProjectionError::CorruptedProjection);
    }
    let checksum_line = lines
        .next()
        .ok_or(GraphProjectionError::CorruptedProjection)?;
    let expected_checksum = checksum_line
        .strip_prefix("checksum\t")
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(GraphProjectionError::CorruptedProjection)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected_checksum {
        return Err(GraphProjectionError::CorruptedProjection);
    }

    let mut revision = None;
    let mut center = None;
    let mut status = None;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for line in payload.lines() {
        let fields = line.split('\t').collect::<Vec<_>>();
        match fields.as_slice() {
            ["revision", value] if revision.is_none() => revision = Some(hex_decode(value)?),
            ["center", value] if center.is_none() => center = Some(decode_document_id(value)?),
            ["status", value] if status.is_none() => status = Some(decode_status(value)?),
            ["node", kind, id] => nodes.push(decode_node(kind, id)?),
            ["edge", kind, id, source, target] => {
                edges.push(decode_edge(kind, id, source, target)?)
            }
            _ => return Err(GraphProjectionError::CorruptedProjection),
        }
    }

    let center = center.ok_or(GraphProjectionError::CorruptedProjection)?;
    let graph = KnowledgeGraph::new_with_center(
        center,
        nodes,
        edges,
        status.ok_or(GraphProjectionError::CorruptedProjection)?,
    )
    .map_err(|_| GraphProjectionError::CorruptedProjection)?;
    GraphProjectionRecord::new_with_revision(
        graph,
        &revision.ok_or(GraphProjectionError::CorruptedProjection)?,
    )
    .map_err(|_| GraphProjectionError::CorruptedProjection)
}

fn decode_node(kind: &str, id: &str) -> Result<GraphNode, GraphProjectionError> {
    let id = hex_decode(id)?;
    match kind {
        "document" => Ok(GraphNode::new_document(
            DocumentId::new(&id).map_err(|_| GraphProjectionError::CorruptedProjection)?,
        )),
        "unresolved_link" => GraphNode::new_unresolved(&id),
        "attachment" => GraphNode::new_attachment(&id),
        "external_link" => GraphNode::new_external_link(&id),
        _ => return Err(GraphProjectionError::CorruptedProjection),
    }
    .map_err(|_| GraphProjectionError::CorruptedProjection)
}

fn decode_edge(
    kind: &str,
    id: &str,
    source: &str,
    target: &str,
) -> Result<GraphEdge, GraphProjectionError> {
    GraphEdge::new(
        &hex_decode(id)?,
        hex_decode(source)?,
        hex_decode(target)?,
        decode_edge_kind(kind)?,
    )
    .map_err(|_| GraphProjectionError::CorruptedProjection)
}

const fn encode_node_kind(kind: GraphNodeKind) -> &'static str {
    match kind {
        GraphNodeKind::Document => "document",
        GraphNodeKind::UnresolvedLink => "unresolved_link",
        GraphNodeKind::Attachment => "attachment",
        GraphNodeKind::ExternalLink => "external_link",
    }
}

const fn encode_edge_kind(kind: GraphEdgeKind) -> &'static str {
    match kind {
        GraphEdgeKind::DocumentLink => "document_link",
        GraphEdgeKind::AttachmentReference => "attachment_reference",
        GraphEdgeKind::ExternalReference => "external_reference",
        GraphEdgeKind::CanvasRelation => "canvas_relation",
    }
}

fn decode_edge_kind(value: &str) -> Result<GraphEdgeKind, GraphProjectionError> {
    match value {
        "document_link" => Ok(GraphEdgeKind::DocumentLink),
        "attachment_reference" => Ok(GraphEdgeKind::AttachmentReference),
        "external_reference" => Ok(GraphEdgeKind::ExternalReference),
        "canvas_relation" => Ok(GraphEdgeKind::CanvasRelation),
        _ => Err(GraphProjectionError::CorruptedProjection),
    }
}

const fn encode_status(status: GraphProjectionStatus) -> &'static str {
    match status {
        GraphProjectionStatus::Clean => "clean",
        GraphProjectionStatus::ReindexRequested => "reindex_requested",
        GraphProjectionStatus::Reindexing => "reindexing",
        GraphProjectionStatus::Degraded => "degraded",
    }
}

fn decode_status(value: &str) -> Result<GraphProjectionStatus, GraphProjectionError> {
    match value {
        "clean" => Ok(GraphProjectionStatus::Clean),
        "reindex_requested" => Ok(GraphProjectionStatus::ReindexRequested),
        "reindexing" => Ok(GraphProjectionStatus::Reindexing),
        "degraded" => Ok(GraphProjectionStatus::Degraded),
        _ => Err(GraphProjectionError::CorruptedProjection),
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_decode(value: &str) -> Result<String, GraphProjectionError> {
    if value.len() % 2 != 0 {
        return Err(GraphProjectionError::CorruptedProjection);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text =
                std::str::from_utf8(pair).map_err(|_| GraphProjectionError::CorruptedProjection)?;
            u8::from_str_radix(text, 16).map_err(|_| GraphProjectionError::CorruptedProjection)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| GraphProjectionError::CorruptedProjection)
}

fn decode_document_id(value: &str) -> Result<DocumentId, GraphProjectionError> {
    DocumentId::new(&hex_decode(value)?).map_err(|_| GraphProjectionError::CorruptedProjection)
}

#[cfg(test)]
mod completion_tests {
    use super::*;

    struct Root(PathBuf);
    impl Root {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("cabinet-graph-completion-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Root {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    fn workspace() -> WorkspaceId { WorkspaceId::new("workspace-1").unwrap() }
    fn center() -> DocumentId { DocumentId::new("center-doc").unwrap() }
    fn record(revision: &str) -> GraphProjectionRecord {
        GraphProjectionRecord::new_with_revision(KnowledgeGraph::new_with_center(
            center(), vec![GraphNode::new_document(center())], vec![], GraphProjectionStatus::Clean,
        ).unwrap(), revision).unwrap()
    }

    #[test]
    fn replace_completion_failure_is_not_success_and_reopen_retry_preserves_record() {
        for existing in [false, true] {
            let root = Root::new();
            let mut store = DurableLocalGraphProjectionStore::new(root.0.clone());
            if existing { store.replace_projection(&workspace(), record("version-0")).unwrap(); }
            let mut called = false;
            let result = store.replace_with_completion(&workspace(), record("version-1"), |_, path| {
                called = true;
                assert_eq!(decode_record(&fs::read_to_string(path).unwrap()).unwrap(), record("version-1"));
                Err(GraphProjectionError::StorageUnavailable)
            });
            assert_eq!(result, Err(GraphProjectionError::StorageUnavailable));
            assert!(called);
            let mut reopened = DurableLocalGraphProjectionStore::new(root.0.clone());
            assert_eq!(reopened.get_projection(&workspace(), &center()).unwrap(), Some(record("version-1")));
            reopened.replace_projection(&workspace(), record("version-1")).unwrap();
            assert_eq!(reopened.get_projection(&workspace(), &center()).unwrap(), Some(record("version-1")));
        }
    }

    #[test]
    fn delete_completion_failure_is_not_success_and_missing_retry_completes() {
        for existing in [false, true] {
            let root = Root::new();
            let mut store = DurableLocalGraphProjectionStore::new(root.0.clone());
            if existing {
                store.replace_projection(&workspace(), record("version-1")).unwrap();
                assert!(store.get_projection(&workspace(), &center()).unwrap().is_some());
            }
            let mut called = false;
            let result = store.delete_with_completion(&workspace(), &center(), |_, path| {
                called = true;
                assert!(!path.exists());
                Err(GraphProjectionError::StorageUnavailable)
            });
            assert_eq!(result, Err(GraphProjectionError::StorageUnavailable));
            assert!(called);
            let mut reopened = DurableLocalGraphProjectionStore::new(root.0.clone());
            reopened.delete_projection(&workspace(), &center()).unwrap();
            assert!(reopened.get_projection(&workspace(), &center()).unwrap().is_none());
        }
    }

    #[test]
    fn replace_completion_drift_is_not_success_or_overwritten() {
        let root = Root::new();
        let mut store = DurableLocalGraphProjectionStore::new(root.0.clone());
        store.replace_projection(&workspace(), record("version-0")).unwrap();
        assert!(store.get_projection(&workspace(), &center()).unwrap().is_some());
        let result = store.replace_with_completion(&workspace(), record("version-1"), |_, path| {
            fs::write(path, encode_record(&record("version-2"))).unwrap();
            Ok(())
        });
        assert_eq!(result, Err(GraphProjectionError::CorruptedProjection));
        assert_eq!(DurableLocalGraphProjectionStore::new(root.0.clone()).get_projection(&workspace(), &center()).unwrap(), Some(record("version-2")));
    }

    #[test]
    fn delete_completion_drift_is_not_success_or_removed_again() {
        let root = Root::new();
        let mut store = DurableLocalGraphProjectionStore::new(root.0.clone());
        store.replace_projection(&workspace(), record("version-1")).unwrap();
        let result = store.delete_with_completion(&workspace(), &center(), |_, path| {
            fs::write(path, encode_record(&record("version-2"))).unwrap();
            Ok(())
        });
        assert_eq!(result, Err(GraphProjectionError::CorruptedProjection));
        assert_eq!(DurableLocalGraphProjectionStore::new(root.0.clone()).get_projection(&workspace(), &center()).unwrap(), Some(record("version-2")));
    }
}
