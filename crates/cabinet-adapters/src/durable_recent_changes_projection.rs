use crate::local_atomic_file::write_text_atomically;
use cabinet_domain::{
    asset::AssetId,
    document::DocumentId,
    projection_work::{ProjectionChangeKind, ProjectionWorkIdentity},
    version::VersionId,
    workspace::WorkspaceId,
};
use cabinet_ports::knowledge_recent_changes_projection::{
    KnowledgeRecentAssetChangeKind, KnowledgeRecentChangesProjectionPort,
    KnowledgeRecentChangesProjectionPortError,
};
use std::{fs, io::ErrorKind, path::PathBuf, time::UNIX_EPOCH};

/// Durable internal current-document change records. Internal identities never cross this boundary.
#[derive(Debug, Clone)]
pub struct DurableRecentChangesProjection {
    root: PathBuf,
}
impl DurableRecentChangesProjection {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    fn path(&self, workspace: &WorkspaceId, document: &DocumentId) -> PathBuf {
        self.root
            .join("knowledge-recent-changes")
            .join(hex(workspace.as_str()))
            .join(format!("{}.change", hex(document.as_str())))
    }
    fn asset_path(&self, workspace: &WorkspaceId, asset: &AssetId) -> PathBuf {
        self.root
            .join("knowledge-recent-assets")
            .join(hex(workspace.as_str()))
            .join(format!("{}.change", asset.as_str()))
    }

    /// Constant-cost optimistic marker for the two current-change directories.
    /// A caller must compare a value captured before and after candidate reads.
    pub fn current_snapshot_marker(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<DurableRecentChangesSnapshotMarker, KnowledgeRecentChangesProjectionPortError> {
        Ok(DurableRecentChangesSnapshotMarker {
            documents: directory_marker(
                &self
                    .root
                    .join("knowledge-recent-changes")
                    .join(hex(workspace.as_str())),
            )?,
            assets: directory_marker(
                &self
                    .root
                    .join("knowledge-recent-assets")
                    .join(hex(workspace.as_str())),
            )?,
        })
    }
    pub fn list_current_document_changes(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Vec<DurableRecentChange>, KnowledgeRecentChangesProjectionPortError> {
        let directory = self
            .root
            .join("knowledge-recent-changes")
            .join(hex(workspace.as_str()));
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(KnowledgeRecentChangesProjectionPortError::StorageUnavailable),
        };
        let mut changes = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)?
                .path();
            if path.extension().and_then(|value| value.to_str()) != Some("change") {
                continue;
            }
            let document = path
                .file_stem()
                .and_then(|value| value.to_str())
                .ok_or(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
            changes.push(decode_change(
                &fs::read_to_string(&path)
                    .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)?,
                DocumentId::new(&unhex(document)?)
                    .map_err(|_| KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?,
            )?);
        }
        changes.sort_by(|left, right| {
            right
                .occurred_at_epoch_ms
                .cmp(&left.occurred_at_epoch_ms)
                .then_with(|| left.document_id.as_str().cmp(right.document_id.as_str()))
        });
        Ok(changes)
    }
    pub fn list_current_asset_changes(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<Vec<DurableRecentAssetChange>, KnowledgeRecentChangesProjectionPortError> {
        let directory = self
            .root
            .join("knowledge-recent-assets")
            .join(hex(workspace.as_str()));
        let entries = match fs::read_dir(directory) {
            Ok(value) => value,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(KnowledgeRecentChangesProjectionPortError::StorageUnavailable),
        };
        let mut changes = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)?
                .path();
            if path.extension().and_then(|value| value.to_str()) != Some("change") {
                continue;
            };
            let asset = path
                .file_stem()
                .and_then(|value| value.to_str())
                .ok_or(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
            let asset_id = AssetId::from_sha256_hex(asset)
                .map_err(|_| KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
            let text = fs::read_to_string(path)
                .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)?;
            let fields = text
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .collect::<std::collections::BTreeMap<_, _>>();
            if fields.get("schema") != Some(&"1") {
                return Err(KnowledgeRecentChangesProjectionPortError::CorruptedProjection);
            };
            let kind = match fields.get("change").copied() {
                Some("attached") => KnowledgeRecentAssetChangeKind::Attached,
                Some("detached") => KnowledgeRecentAssetChangeKind::Detached,
                _ => return Err(KnowledgeRecentChangesProjectionPortError::CorruptedProjection),
            };
            let occurred_at_epoch_ms = fields
                .get("occurred_at_epoch_ms")
                .and_then(|value| value.parse().ok())
                .filter(|value: &u64| *value > 0)
                .ok_or(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
            changes.push(DurableRecentAssetChange {
                asset_id,
                kind,
                occurred_at_epoch_ms,
            });
        }
        changes.sort_by(|left, right| right.occurred_at_epoch_ms.cmp(&left.occurred_at_epoch_ms));
        Ok(changes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRecentChangesSnapshotMarker {
    documents: Option<u128>,
    assets: Option<u128>,
}

fn directory_marker(
    path: &std::path::Path,
) -> Result<Option<u128>, KnowledgeRecentChangesProjectionPortError> {
    match fs::metadata(path) {
        Ok(metadata) => metadata
            .modified()
            .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)
            .and_then(|time| {
                time.duration_since(UNIX_EPOCH)
                    .map(|duration| Some(duration.as_nanos()))
                    .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)
            }),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(KnowledgeRecentChangesProjectionPortError::StorageUnavailable),
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRecentChange {
    document_id: DocumentId,
    change_kind: ProjectionChangeKind,
    occurred_at_epoch_ms: u64,
}
impl DurableRecentChange {
    pub fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub const fn change_kind(&self) -> ProjectionChangeKind {
        self.change_kind
    }
    pub const fn occurred_at_epoch_ms(&self) -> u64 {
        self.occurred_at_epoch_ms
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRecentAssetChange {
    asset_id: AssetId,
    kind: KnowledgeRecentAssetChangeKind,
    occurred_at_epoch_ms: u64,
}
impl DurableRecentAssetChange {
    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }
    pub const fn kind(&self) -> KnowledgeRecentAssetChangeKind {
        self.kind
    }
    pub const fn occurred_at_epoch_ms(&self) -> u64 {
        self.occurred_at_epoch_ms
    }
}
impl KnowledgeRecentChangesProjectionPort for DurableRecentChangesProjection {
    fn replace_current_document_change(
        &mut self,
        identity: ProjectionWorkIdentity,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        let Some(occurred_at) = identity.occurred_at_epoch_ms() else {
            return Err(KnowledgeRecentChangesProjectionPortError::MissingOccurredAt);
        };
        let payload = format!(
            "schema\t1\nversion\t{}\nchange\t{}\noccurred_at_epoch_ms\t{occurred_at}\n",
            hex(identity.version_id().as_str()),
            identity.change_kind().as_str()
        );
        write_text_atomically(
            &self.path(identity.workspace_id(), identity.document_id()),
            payload,
        )
        .map(|_| ())
        .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)
    }
    fn remove_current_document_change(
        &mut self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        match fs::remove_file(self.path(workspace, document)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(KnowledgeRecentChangesProjectionPortError::StorageUnavailable),
        }
    }
    fn replace_current_asset_change(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        kind: KnowledgeRecentAssetChangeKind,
        occurred_at_epoch_ms: u64,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        if occurred_at_epoch_ms == 0 {
            return Err(KnowledgeRecentChangesProjectionPortError::MissingOccurredAt);
        }
        let kind = match kind {
            KnowledgeRecentAssetChangeKind::Attached => "attached",
            KnowledgeRecentAssetChangeKind::Detached => "detached",
        };
        write_text_atomically(
            &self.asset_path(workspace, asset),
            format!("schema\t1\nchange\t{kind}\noccurred_at_epoch_ms\t{occurred_at_epoch_ms}\n"),
        )
        .map(|_| ())
        .map_err(|_| KnowledgeRecentChangesProjectionPortError::StorageUnavailable)
    }
    fn remove_current_asset_change(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        match fs::remove_file(self.asset_path(workspace, asset)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(KnowledgeRecentChangesProjectionPortError::StorageUnavailable),
        }
    }
}
fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn unhex(value: &str) -> Result<String, KnowledgeRecentChangesProjectionPortError> {
    if value.len() % 2 != 0 {
        return Err(KnowledgeRecentChangesProjectionPortError::CorruptedProjection);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|part| u8::from_str_radix(part, 16).ok())
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
    String::from_utf8(bytes)
        .map_err(|_| KnowledgeRecentChangesProjectionPortError::CorruptedProjection)
}
fn decode_change(
    value: &str,
    document_id: DocumentId,
) -> Result<DurableRecentChange, KnowledgeRecentChangesProjectionPortError> {
    let fields = value
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect::<std::collections::BTreeMap<_, _>>();
    if fields.get("schema") != Some(&"1") {
        return Err(KnowledgeRecentChangesProjectionPortError::CorruptedProjection);
    }
    VersionId::new(&unhex(fields.get("version").ok_or(
        KnowledgeRecentChangesProjectionPortError::CorruptedProjection,
    )?)?)
    .map_err(|_| KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
    let kind = match fields.get("change").copied() {
        Some("created") => ProjectionChangeKind::Created,
        Some("updated") => ProjectionChangeKind::Updated,
        Some("restored") => ProjectionChangeKind::Restored,
        Some("renamed") => ProjectionChangeKind::Renamed,
        Some("asset_attached") => ProjectionChangeKind::AssetAttached,
        Some("asset_detached") => ProjectionChangeKind::AssetDetached,
        _ => return Err(KnowledgeRecentChangesProjectionPortError::CorruptedProjection),
    };
    let occurred_at_epoch_ms = fields
        .get("occurred_at_epoch_ms")
        .ok_or(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?
        .parse()
        .ok()
        .filter(|value: &u64| *value > 0)
        .ok_or(KnowledgeRecentChangesProjectionPortError::CorruptedProjection)?;
    Ok(DurableRecentChange {
        document_id,
        change_kind: kind,
        occurred_at_epoch_ms,
    })
}
