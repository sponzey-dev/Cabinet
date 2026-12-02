use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::local_atomic_file::write_text_atomically;
use cabinet_domain::asset::{AssetAssociation, AssetId};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::{
    AssetAssociationCatalog, AssetAssociationCatalogError, AssetAssociationLinkOutcome,
    AssetAssociationUnlinkOutcome,
};

const SCHEMA: &str = "schema\t1";
pub(crate) const MAX_CURRENT_ASSOCIATION_RECORD_BYTES: usize = 16 * 1024;

/// Exact canonical codec budget, shared by producers and complete current-reference reads.
/// No encoded label/document allocation is needed to reject an oversized request.
pub(crate) fn current_association_record_fits(document: &DocumentId, label: &str) -> bool {
    let fixed = SCHEMA.len() + 1 + "checksum\t".len() + 16 + 1
        + "asset\t".len() + 64 + 1 + "document\t".len() + 1 + "label\t".len() + 1;
    document.as_str().len().checked_mul(2)
        .and_then(|document_bytes| fixed.checked_add(document_bytes))
        .and_then(|bytes| label.len().checked_mul(2).and_then(|label_bytes| bytes.checked_add(label_bytes)))
        .is_some_and(|bytes| bytes <= MAX_CURRENT_ASSOCIATION_RECORD_BYTES)
}
#[derive(Debug, Clone)]
pub struct DurableAssetAssociationCatalog {
    root: PathBuf,
    #[cfg(test)]
    blocked_link_asset: Option<AssetId>,
}
impl DurableAssetAssociationCatalog {
    pub fn new(root: PathBuf) -> Self {
        Self { root, #[cfg(test)] blocked_link_asset: None }
    }

    #[cfg(test)]
    pub(crate) fn block_link_publication_for_test(&mut self, asset: AssetId) {
        self.blocked_link_asset = Some(asset);
    }
    fn link_with_completion(
        &self,
        workspace: &WorkspaceId,
        association: AssetAssociation,
        complete: impl FnOnce(&Path) -> Result<(), AssetAssociationCatalogError>,
    ) -> Result<AssetAssociationLinkOutcome, AssetAssociationCatalogError> {
        if !current_association_record_fits(association.document_id(), association.label()) {
            return Err(AssetAssociationCatalogError::CorruptedRecord);
        }
        let path = self.path(workspace, association.asset_id(), association.document_id());
        self.validate_namespace(&self.asset_root(workspace, association.asset_id()))?;
        let outcome = if record_exists(&path)? {
            if read_owned(&path, association.asset_id(), Some(association.document_id()))? != association {
                return Err(AssetAssociationCatalogError::Conflict);
            }
            AssetAssociationLinkOutcome::AlreadyLinked
        } else {
            #[cfg(test)]
            if self.blocked_link_asset.as_ref() == Some(association.asset_id()) {
                // Instance-owned fault after admission exercises the real atomic I/O error.
                fs::write(self.asset_root(workspace, association.asset_id()), b"synthetic publication blocker")
                    .map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?;
            }
            write_text_atomically(&path, encode(&association))
                .map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?;
            AssetAssociationLinkOutcome::Linked
        };
        // A matching record can be a retry after rename but before its directory barrier.
        complete(&path)?;
        self.validate_namespace(&self.asset_root(workspace, association.asset_id()))?;
        if read_owned(&path, association.asset_id(), Some(association.document_id()))? != association {
            return Err(AssetAssociationCatalogError::Conflict);
        }
        Ok(outcome)
    }
    fn complete_link_directories(&self, path: &Path) -> Result<(), AssetAssociationCatalogError> {
        #[cfg(target_os = "macos")]
        {
            let mut files = Vec::new();
            let mut paths = Vec::new();
            self.complete_link_directories_with(path, |directory| {
                files.push(fs::File::open(directory).map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?);
                paths.push(directory.to_path_buf());
                Ok(())
            })?;
            crate::local_atomic_file::sync_publication_directory_chain(&files)
                .map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?;
            for directory in paths { self.validate_namespace(&directory)?; }
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        { self.complete_link_directories_with(path, |directory| self.sync_association_directory(directory)) }
    }
    fn complete_link_directories_with(
        &self,
        path: &Path,
        mut sync: impl FnMut(&Path) -> Result<(), AssetAssociationCatalogError>,
    ) -> Result<(), AssetAssociationCatalogError> {
        if self.root.as_os_str().is_empty() || path.strip_prefix(&self.root).is_err() {
            return Err(AssetAssociationCatalogError::CorruptedRecord);
        }
        let mut directory = path.parent().ok_or(AssetAssociationCatalogError::StorageUnavailable)?;
        loop {
            self.validate_namespace(directory)?;
            sync(directory)?;
            self.validate_namespace(directory)?;
            if directory == self.root { return Ok(()); }
            directory = directory.parent().ok_or(AssetAssociationCatalogError::StorageUnavailable)?;
        }
    }
    fn unlink_with_completion(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        document: &DocumentId,
        complete: impl FnOnce(&Path) -> Result<(), AssetAssociationCatalogError>,
    ) -> Result<AssetAssociationUnlinkOutcome, AssetAssociationCatalogError> {
        self.validate_namespace(&self.asset_root(workspace, asset))?;
        let path = self.path(workspace, asset, document);
        let parent = path.parent().ok_or(AssetAssociationCatalogError::StorageUnavailable)?;
        let outcome = if record_exists(&path)? {
            read_owned(&path, asset, Some(document))?;
            fs::remove_file(&path).map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?;
            AssetAssociationUnlinkOutcome::Unlinked
        } else {
            // A previous attempt may have removed the leaf before its barrier failed.
            // An initial missing namespace requires no creation or durability work.
            match fs::symlink_metadata(parent) {
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(AssetAssociationUnlinkOutcome::NotLinked),
                Err(_) => return Err(AssetAssociationCatalogError::StorageUnavailable),
                Ok(_) => (),
            }
            AssetAssociationUnlinkOutcome::NotLinked
        };
        complete(&path)?;
        self.validate_namespace(parent)?;
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(outcome),
            Err(_) => Err(AssetAssociationCatalogError::StorageUnavailable),
            Ok(metadata) if metadata.file_type().is_symlink() => Err(AssetAssociationCatalogError::CorruptedRecord),
            Ok(metadata) if metadata.is_file() => Err(AssetAssociationCatalogError::Conflict),
            Ok(_) => Err(AssetAssociationCatalogError::StorageUnavailable),
        }
    }
    fn sync_unlink_parent(&self, path: &Path) -> Result<(), AssetAssociationCatalogError> {
        let parent = path.parent().ok_or(AssetAssociationCatalogError::StorageUnavailable)?;
        self.sync_association_directory(parent)
    }
    fn sync_association_directory(&self, path: &Path) -> Result<(), AssetAssociationCatalogError> {
        self.validate_namespace(path)?;
        let directory = fs::File::open(path).map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?;
        if !directory.metadata().map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?.is_dir() {
            return Err(AssetAssociationCatalogError::StorageUnavailable);
        }
        directory.sync_all().map_err(|_| AssetAssociationCatalogError::StorageUnavailable)
    }
    /// Applying replay cannot infer durability from an absent association leaf.
    /// Empty asset directories retain the deleted entry's barrier address. The caller
    /// keeps the existing workspace mutation lease through completion and Ready readback.
    pub(crate) fn complete_unlink_recovery(&self, workspace: &WorkspaceId) -> Result<(), AssetAssociationCatalogError> {
        self.complete_unlink_recovery_with_sync(workspace, |directory| self.sync_association_directory(directory))
    }
    fn complete_unlink_recovery_with_sync(
        &self,
        workspace: &WorkspaceId,
        mut sync: impl FnMut(&Path) -> Result<(), AssetAssociationCatalogError>,
    ) -> Result<(), AssetAssociationCatalogError> {
        let root = self.workspace_root(workspace);
        self.validate_namespace(&root)?;
        match fs::symlink_metadata(&root) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err(AssetAssociationCatalogError::StorageUnavailable),
            Ok(metadata) if metadata.file_type().is_symlink() => return Err(AssetAssociationCatalogError::CorruptedRecord),
            Ok(metadata) if !metadata.is_dir() => return Err(AssetAssociationCatalogError::StorageUnavailable),
            Ok(_) => (),
        }
        let entries = match fs::read_dir(&root) {
            Ok(entries) => entries,
            Err(_) => return Err(AssetAssociationCatalogError::StorageUnavailable),
        };
        // Stream existing owned directories; do not invent a new row/document limit.
        for entry in entries {
            let path = entry.map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?.path();
            let name = path.file_name().and_then(|name| name.to_str()).ok_or(AssetAssociationCatalogError::CorruptedRecord)?;
            let asset = AssetId::from_sha256_hex(name).map_err(|_| AssetAssociationCatalogError::CorruptedRecord)?;
            if asset.as_str() != name { return Err(AssetAssociationCatalogError::CorruptedRecord); }
            self.validate_namespace(&path)?;
            if !fs::symlink_metadata(&path).map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?.is_dir() {
                return Err(AssetAssociationCatalogError::StorageUnavailable);
            }
            sync(&path)?;
            self.validate_namespace(&path)?;
            if !fs::symlink_metadata(&path).map_err(|_| AssetAssociationCatalogError::StorageUnavailable)?.is_dir() {
                return Err(AssetAssociationCatalogError::StorageUnavailable);
            }
        }
        Ok(())
    }
    fn workspace_root(&self, workspace: &WorkspaceId) -> PathBuf {
        self.root
            .join("assets/associations")
            .join(hex(workspace.as_str()))
            .join("by-asset")
    }
    fn asset_root(&self, workspace: &WorkspaceId, asset: &AssetId) -> PathBuf {
        self.workspace_root(workspace).join(asset.as_str())
    }
    fn path(&self, workspace: &WorkspaceId, asset: &AssetId, document: &DocumentId) -> PathBuf {
        self.asset_root(workspace, asset)
            .join(format!("{}.link", hex(document.as_str())))
    }

    fn validate_namespace(&self, directory: &Path) -> Result<(), AssetAssociationCatalogError> {
        let relative = directory.strip_prefix(&self.root)
            .map_err(|_| AssetAssociationCatalogError::CorruptedRecord)?;
        let mut path = self.root.clone();
        for part in std::iter::once(None).chain(relative.components().map(Some)) {
            if let Some(part) = part {
                path.push(part);
            }
            match fs::symlink_metadata(&path) {
                Ok(metadata) if metadata.file_type().is_symlink() => return Err(AssetAssociationCatalogError::CorruptedRecord),
                Ok(metadata) if metadata.is_dir() => (),
                // Unlike a redirect, a plain occupied directory is unavailable storage.
                Ok(_) => return Err(AssetAssociationCatalogError::StorageUnavailable),
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                Err(_) => return Err(AssetAssociationCatalogError::StorageUnavailable),
            }
        }
        Ok(())
    }

    /// Complete, bounded workspace snapshot for destructive guards, unlike the paged public
    /// listings. Every identity/path and record is validated; no partial result is returned.
    /// The caller holds the common workspace mutation claim. Ancestor storage is validated
    /// here so a redirected association namespace cannot authorize a participating writer.
    /// Limits outside 1..=50,000 fail before storage access, never as an empty snapshot.
    pub fn list_workspace_associations_complete(
        &self,
        workspace: &WorkspaceId,
        limit: usize,
    ) -> Result<
        Vec<AssetAssociation>,
        cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError,
    > {
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
        if !(1..=50_000).contains(&limit) {
            return Err(Error::LimitExceeded);
        }
        crate::local_reference_snapshot_io::validate_directories(
            &self.root,
            &self.workspace_root(workspace),
        )?;
        let roots = match fs::read_dir(self.workspace_root(workspace)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(Error::StorageUnavailable),
        };
        let mut result = Vec::new();
        for (index, entry) in roots.enumerate() {
            if index >= 50_000 {
                return Err(Error::LimitExceeded);
            }
            let path = entry.map_err(|_| Error::StorageUnavailable)?.path();
            let metadata = fs::symlink_metadata(&path).map_err(|_| Error::StorageUnavailable)?;
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err(Error::CorruptedSource);
            }
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or(Error::CorruptedSource)?;
            let asset = AssetId::from_sha256_hex(name).map_err(|_| Error::CorruptedSource)?;
            if asset.as_str() != name {
                return Err(Error::CorruptedSource);
            }
            for (index, entry) in fs::read_dir(&path)
                .map_err(|_| Error::StorageUnavailable)?
                .enumerate()
            {
                if index >= 50_000 {
                    return Err(Error::LimitExceeded);
                }
                let path = entry.map_err(|_| Error::StorageUnavailable)?.path();
                let metadata =
                    fs::symlink_metadata(&path).map_err(|_| Error::StorageUnavailable)?;
                if !metadata.is_file() || metadata.file_type().is_symlink() {
                    return Err(Error::CorruptedSource);
                }
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or(Error::CorruptedSource)?;
                if name.contains(".link.tmp.") {
                    continue;
                }
                let encoded = name.strip_suffix(".link").ok_or(Error::CorruptedSource)?;
                let document =
                    DocumentId::new(&unhex(encoded).map_err(|_| Error::CorruptedSource)?)
                        .map_err(|_| Error::CorruptedSource)?;
                if hex(document.as_str()) != encoded {
                    return Err(Error::CorruptedSource);
                }
                if result.len() >= limit || metadata.len() > MAX_CURRENT_ASSOCIATION_RECORD_BYTES as u64 {
                    return Err(Error::LimitExceeded);
                }
                let text = crate::local_reference_snapshot_io::read_bounded_text(
                    &path,
                    MAX_CURRENT_ASSOCIATION_RECORD_BYTES as u64,
                    Error::CorruptedSource,
                )?;
                let association = decode(&text).map_err(|error| match error {
                    AssetAssociationCatalogError::UnsupportedSchema => Error::UnsupportedSchema,
                    AssetAssociationCatalogError::StorageUnavailable => Error::StorageUnavailable,
                    _ => Error::CorruptedSource,
                })?;
                if association.asset_id() != &asset || association.document_id() != &document {
                    return Err(Error::CorruptedSource);
                }
                result.push(association);
            }
        }
        result.sort_by(|a, b| {
            a.document_id()
                .as_str()
                .cmp(b.document_id().as_str())
                .then_with(|| a.asset_id().as_str().cmp(b.asset_id().as_str()))
        });
        Ok(result)
    }
}
impl AssetAssociationCatalog for DurableAssetAssociationCatalog {
    fn link(
        &mut self,
        workspace: &WorkspaceId,
        association: AssetAssociation,
    ) -> Result<AssetAssociationLinkOutcome, AssetAssociationCatalogError> {
        self.link_with_completion(workspace, association, |path| self.complete_link_directories(path))
    }
    fn unlink(
        &mut self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        document: &DocumentId,
    ) -> Result<AssetAssociationUnlinkOutcome, AssetAssociationCatalogError> {
        self.unlink_with_completion(workspace, asset, document, |path| self.sync_unlink_parent(path))
    }
    fn list_documents(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        limit: usize,
    ) -> Result<Vec<AssetAssociation>, AssetAssociationCatalogError> {
        validate_limit(limit)?;
        self.validate_namespace(&self.asset_root(workspace, asset))?;
        let mut paths = read_paths(self.asset_root(workspace, asset))?;
        paths.sort();
        paths
            .into_iter()
            .filter(|path| path.extension().and_then(|v| v.to_str()) == Some("link"))
            .take(limit)
            .map(|path| read_owned(&path, asset, None))
            .collect()
    }
    fn list_assets(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        limit: usize,
    ) -> Result<Vec<AssetAssociation>, AssetAssociationCatalogError> {
        validate_limit(limit)?;
        self.validate_namespace(&self.workspace_root(workspace))?;
        let roots = read_paths(self.workspace_root(workspace))?;
        let mut result = Vec::new();
        for root in roots {
            self.validate_namespace(&root)?;
            let name = root.file_name().and_then(|name| name.to_str())
                .ok_or(AssetAssociationCatalogError::CorruptedRecord)?;
            let asset = AssetId::from_sha256_hex(name)
                .map_err(|_| AssetAssociationCatalogError::CorruptedRecord)?;
            if asset.as_str() != name {
                return Err(AssetAssociationCatalogError::CorruptedRecord);
            }
            let path = root.join(format!("{}.link", hex(document.as_str())));
            if record_exists(&path)? {
                result.push(read_owned(&path, &asset, Some(document))?);
                if result.len() == limit {
                    break;
                }
            }
        }
        result.sort_by(|a, b| a.asset_id().as_str().cmp(b.asset_id().as_str()));
        Ok(result)
    }
    fn reference_count(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<u64, AssetAssociationCatalogError> {
        Ok(self.list_documents(workspace, asset, 500)?.len() as u64)
    }
}
fn record_exists(path: &Path) -> Result<bool, AssetAssociationCatalogError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(AssetAssociationCatalogError::StorageUnavailable),
    }
}

fn read_owned(path: &Path, asset: &AssetId, document: Option<&DocumentId>) -> Result<AssetAssociation, AssetAssociationCatalogError> {
    let association = read(path)?;
    let expected_name = format!("{}.link", hex(association.document_id().as_str()));
    if association.asset_id() != asset
        || document.is_some_and(|document| association.document_id() != document)
        || path.file_name().and_then(|name| name.to_str()) != Some(expected_name.as_str())
    {
        return Err(AssetAssociationCatalogError::CorruptedRecord);
    }
    Ok(association)
}

fn validate_limit(limit: usize) -> Result<(), AssetAssociationCatalogError> {
    if limit == 0 || limit > 500 {
        Err(AssetAssociationCatalogError::InvalidLimit)
    } else {
        Ok(())
    }
}
fn read_paths(root: PathBuf) -> Result<Vec<PathBuf>, AssetAssociationCatalogError> {
    match fs::read_dir(root) {
        Ok(entries) => entries
            .map(|entry| {
                entry
                    .map(|value| value.path())
                    .map_err(|_| AssetAssociationCatalogError::StorageUnavailable)
            })
            .collect(),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(_) => Err(AssetAssociationCatalogError::StorageUnavailable),
    }
}
fn encode(value: &AssetAssociation) -> String {
    let payload = format!(
        "asset\t{}\ndocument\t{}\nlabel\t{}\n",
        value.asset_id().as_str(),
        hex(value.document_id().as_str()),
        hex(value.label())
    );
    format!(
        "{SCHEMA}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}
fn read(path: &Path) -> Result<AssetAssociation, AssetAssociationCatalogError> {
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => return Err(AssetAssociationCatalogError::CorruptedRecord),
        Ok(metadata) if metadata.is_file() => (),
        // Preserve unavailable-storage semantics for non-redirected occupied leaves.
        Ok(_) | Err(_) => return Err(AssetAssociationCatalogError::StorageUnavailable),
    }
    let text = crate::local_reference_snapshot_io::read_bounded_text(
        path, MAX_CURRENT_ASSOCIATION_RECORD_BYTES as u64, Error::StorageUnavailable,
    ).map_err(|error| match error {
        Error::StorageUnavailable => AssetAssociationCatalogError::StorageUnavailable,
        _ => AssetAssociationCatalogError::CorruptedRecord,
    })?;
    decode(&text)
}
fn decode(text: &str) -> Result<AssetAssociation, AssetAssociationCatalogError> {
    let mut lines = text.lines();
    match lines.next() {
        Some(SCHEMA) => {}
        Some(line) if line.starts_with("schema\t") => {
            return Err(AssetAssociationCatalogError::UnsupportedSchema);
        }
        _ => return Err(AssetAssociationCatalogError::CorruptedRecord),
    }
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|v| u64::from_str_radix(v, 16).ok())
        .ok_or(AssetAssociationCatalogError::CorruptedRecord)?;
    let payload = format!("{}\n", lines.collect::<Vec<_>>().join("\n"));
    if checksum(payload.as_bytes()) != expected {
        return Err(AssetAssociationCatalogError::CorruptedRecord);
    }
    let fields = payload
        .lines()
        .map(|line| line.split_once('\t'))
        .collect::<Option<Vec<_>>>()
        .ok_or(AssetAssociationCatalogError::CorruptedRecord)?;
    let find = |key: &str| {
        fields
            .iter()
            .find_map(|(name, value)| (*name == key).then_some(*value))
            .ok_or(AssetAssociationCatalogError::CorruptedRecord)
    };
    AssetAssociation::new(
        AssetId::from_sha256_hex(find("asset")?)
            .map_err(|_| AssetAssociationCatalogError::CorruptedRecord)?,
        DocumentId::new(&unhex(find("document")?)?)
            .map_err(|_| AssetAssociationCatalogError::CorruptedRecord)?,
        &unhex(find("label")?)?,
    )
    .map_err(|_| AssetAssociationCatalogError::CorruptedRecord)
}
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

#[cfg(test)]
mod unlink_completion_tests {
    use super::*;
    use std::cell::Cell;

    struct Fixture {
        root: PathBuf,
        catalog: DurableAssetAssociationCatalog,
        workspace: WorkspaceId,
        asset: AssetId,
        document: DocumentId,
    }
    impl Fixture {
        fn new(label: &str) -> Self {
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("cabinet-unlink-completion-{label}-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let mut catalog = DurableAssetAssociationCatalog::new(root.clone());
            let workspace = WorkspaceId::new("workspace-1").unwrap();
            let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
            let document = DocumentId::new("doc-1").unwrap();
            for doc in [&document, &DocumentId::new("doc-2").unwrap()] {
                catalog.link(&workspace, AssetAssociation::new(asset.clone(), doc.clone(), "Shared attachment").unwrap()).unwrap();
            }
            fs::write(root.join("owned-original"), b"synthetic original bytes").unwrap();
            Self { root, catalog, workspace, asset, document }
        }
        fn path(&self) -> PathBuf {
            self.catalog.path(&self.workspace, &self.asset, &self.document)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
    }

    #[test]
    fn link_completion_syncs_owned_ancestor_chain_and_propagates_each_failure() {
        let fixture = Fixture::new("link-chain");
        let path = fixture.path();
        let bytes = fs::read(&path).unwrap();
        let mut expected = Vec::new();
        let mut directory = path.parent().unwrap();
        loop {
            expected.push(directory.to_path_buf());
            if directory == fixture.root { break; }
            directory = directory.parent().unwrap();
        }
        assert_eq!(expected.len(), 6);
        let mut visited = Vec::new();
        fixture.catalog.complete_link_directories_with(&path, |directory| {
            visited.push(directory.to_path_buf());
            fixture.catalog.sync_association_directory(directory)
        }).unwrap();
        assert_eq!(visited, expected);
        for fail_at in 0..expected.len() {
            let mut visited = Vec::new();
            let result = fixture.catalog.complete_link_directories_with(&path, |directory| {
                visited.push(directory.to_path_buf());
                if visited.len() == fail_at + 1 { Err(AssetAssociationCatalogError::StorageUnavailable) } else { Ok(()) }
            });
            assert_eq!(result, Err(AssetAssociationCatalogError::StorageUnavailable));
            assert_eq!(visited, expected[..=fail_at]);
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        assert_eq!(fixture.catalog.complete_link_directories_with(&fixture.root.parent().unwrap().join("foreign"), |_| panic!("outside ownership")), Err(AssetAssociationCatalogError::CorruptedRecord));
    }

    #[test]
    fn link_completion_failure_is_not_success_after_fresh_publication() {
        let fixture = Fixture::new("link-fresh");
        let association = AssetAssociation::new(fixture.asset.clone(), DocumentId::new("doc-3").unwrap(), "New attachment").unwrap();
        let called = Cell::new(false);
        let result = fixture.catalog.link_with_completion(&fixture.workspace, association.clone(), |path| {
            assert_eq!(read_owned(path, association.asset_id(), Some(association.document_id())).unwrap(), association);
            called.set(true);
            Err(AssetAssociationCatalogError::StorageUnavailable)
        });
        assert_eq!((result.err(), called.get()), (Some(AssetAssociationCatalogError::StorageUnavailable), true));
        assert_eq!(fixture.catalog.list_documents(&fixture.workspace, &fixture.asset, 10).unwrap().len(), 3);
        assert_eq!(fs::read(fixture.root.join("owned-original")).unwrap(), b"synthetic original bytes");
    }

    #[test]
    fn link_completion_failure_is_not_already_linked_on_existing_retry() {
        let fixture = Fixture::new("link-existing");
        let before = fs::read(fixture.path()).unwrap();
        let association = read_owned(&fixture.path(), &fixture.asset, Some(&fixture.document)).unwrap();
        let called = Cell::new(false);
        let result = fixture.catalog.link_with_completion(&fixture.workspace, association, |_| {
            called.set(true);
            Err(AssetAssociationCatalogError::StorageUnavailable)
        });
        assert_eq!((result.err(), called.get()), (Some(AssetAssociationCatalogError::StorageUnavailable), true));
        assert_eq!(fs::read(fixture.path()).unwrap(), before);
    }

    #[test]
    fn link_completion_drift_preserves_replacement_and_reports_conflict() {
        let fixture = Fixture::new("link-drift");
        let original = read_owned(&fixture.path(), &fixture.asset, Some(&fixture.document)).unwrap();
        let replacement = AssetAssociation::new(fixture.asset.clone(), fixture.document.clone(), "Replacement attachment").unwrap();
        let bytes = encode(&replacement).into_bytes();
        let result = fixture.catalog.link_with_completion(&fixture.workspace, original, |path| {
            fs::write(path, &bytes).unwrap();
            Ok(())
        });
        assert_eq!((result.err(), fs::read(fixture.path()).unwrap() == bytes), (Some(AssetAssociationCatalogError::Conflict), true));
    }

    #[test]
    fn post_remove_completion_failure_is_not_success_and_preserves_other_references() {
        let fixture = Fixture::new("post-remove-failure");
        let called = Cell::new(false);
        let result = fixture.catalog.unlink_with_completion(&fixture.workspace, &fixture.asset, &fixture.document, |path| {
            assert_eq!(fs::symlink_metadata(path).unwrap_err().kind(), ErrorKind::NotFound);
            called.set(true);
            Err(AssetAssociationCatalogError::StorageUnavailable)
        });
        assert_eq!((result.err(), called.get()), (Some(AssetAssociationCatalogError::StorageUnavailable), true));
        assert!(!fixture.path().exists());
        let remaining = fixture.catalog.list_documents(&fixture.workspace, &fixture.asset, 10).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].document_id().as_str(), "doc-2");
        assert_eq!(fs::read(fixture.root.join("owned-original")).unwrap(), b"synthetic original bytes");
    }

    #[test]
    fn missing_leaf_retry_finishes_completion_before_reporting_not_linked() {
        let mut fixture = Fixture::new("missing-retry");
        fixture.catalog.unlink(&fixture.workspace, &fixture.asset, &fixture.document).unwrap();
        let called = Cell::new(false);
        let result = fixture.catalog.unlink_with_completion(&fixture.workspace, &fixture.asset, &fixture.document, |_| {
            called.set(true);
            Err(AssetAssociationCatalogError::StorageUnavailable)
        });
        assert_eq!((result.err(), called.get()), (Some(AssetAssociationCatalogError::StorageUnavailable), true));
    }

    #[test]
    fn post_completion_readback_drift_is_not_success_or_a_second_delete() {
        let fixture = Fixture::new("readback-drift");
        let replacement = encode(&AssetAssociation::new(fixture.asset.clone(), fixture.document.clone(), "New association").unwrap());
        let result = fixture.catalog.unlink_with_completion(&fixture.workspace, &fixture.asset, &fixture.document, |path| {
            fs::write(path, &replacement).unwrap();
            Ok(())
        });
        assert_eq!((result.err(), fs::read(fixture.path()).ok()),
            (Some(AssetAssociationCatalogError::Conflict), Some(replacement.into_bytes())));
    }

    #[test]
    fn recovery_completes_empty_and_shared_directories_without_changing_records() {
        let mut fixture = Fixture::new("recovery-directories");
        fixture.catalog.unlink(&fixture.workspace, &fixture.asset, &fixture.document).unwrap();
        let empty_asset = AssetId::from_sha256_hex(&"b".repeat(64)).unwrap();
        let empty = fixture.catalog.asset_root(&fixture.workspace, &empty_asset);
        fs::create_dir(&empty).unwrap();
        let shared = fixture.catalog.asset_root(&fixture.workspace, &fixture.asset);
        let other_leaf = fixture.catalog.path(&fixture.workspace, &fixture.asset, &DocumentId::new("doc-2").unwrap());
        let before = fs::read(&other_leaf).unwrap();
        let mut seen = Vec::new();
        fixture.catalog.complete_unlink_recovery_with_sync(&fixture.workspace, |directory| {
            seen.push(directory.to_owned());
            fixture.catalog.sync_association_directory(directory)
        }).unwrap();
        seen.sort();
        assert_eq!(seen, vec![shared, empty]);
        assert_eq!(fs::read(other_leaf).unwrap(), before);
        assert!(!fixture.path().exists());
        assert_eq!(fs::read(fixture.root.join("owned-original")).unwrap(), b"synthetic original bytes");
        let called = Cell::new(0);
        assert_eq!(fixture.catalog.complete_unlink_recovery_with_sync(&fixture.workspace, |_| {
            called.set(called.get() + 1);
            Err(AssetAssociationCatalogError::StorageUnavailable)
        }), Err(AssetAssociationCatalogError::StorageUnavailable));
        assert_eq!(called.get(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn recovery_directory_redirect_after_barrier_is_not_certified() {
        let fixture = Fixture::new("recovery-redirect");
        let saved = fixture.root.join("saved-owned-directory");
        let other_leaf = fixture.catalog.path(&fixture.workspace, &fixture.asset, &DocumentId::new("doc-2").unwrap());
        let before = fs::read(&other_leaf).unwrap();
        let result = fixture.catalog.complete_unlink_recovery_with_sync(&fixture.workspace, |directory| {
            fs::rename(directory, &saved).unwrap();
            std::os::unix::fs::symlink(&saved, directory).unwrap();
            Ok(())
        });
        assert_eq!(result, Err(AssetAssociationCatalogError::CorruptedRecord));
        assert_eq!(fs::read(saved.join(other_leaf.file_name().unwrap())).unwrap(), before);
    }

    #[test]
    fn initially_missing_namespace_needs_no_barrier_or_creation() {
        let fixture = Fixture::new("initial-missing");
        let missing = fixture.root.join("missing-owned-root");
        let catalog = DurableAssetAssociationCatalog::new(missing.clone());
        assert_eq!(catalog.complete_unlink_recovery_with_sync(&fixture.workspace, |_| panic!("no directory exists to synchronize")), Ok(()));
        assert_eq!(catalog.unlink_with_completion(&fixture.workspace, &fixture.asset, &fixture.document, |_| panic!("no parent exists")), Ok(AssetAssociationUnlinkOutcome::NotLinked));
        assert!(!missing.exists());
    }
}
fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn unhex(value: &str) -> Result<String, AssetAssociationCatalogError> {
    if !value.len().is_multiple_of(2) {
        return Err(AssetAssociationCatalogError::CorruptedRecord);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair)
                .map_err(|_| AssetAssociationCatalogError::CorruptedRecord)?;
            u8::from_str_radix(text, 16).map_err(|_| AssetAssociationCatalogError::CorruptedRecord)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| AssetAssociationCatalogError::CorruptedRecord)
}

#[cfg(test)]
mod capacity_tests {
    use super::*;

    #[test]
    fn preflight_matches_actual_hex_codec_at_unicode_and_nearest_byte_boundaries() {
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        for document in ["doc-1", "문서"] {
            let document = DocumentId::new(document).unwrap();
            let fixed = encode(&AssetAssociation::new(asset.clone(), document.clone(), "L").unwrap()).len() - 2;
            let largest_label = (MAX_CURRENT_ASSOCIATION_RECORD_BYTES - fixed) / 2;
            for label in ["한글 \"quote\" \\path".to_string(), "L".repeat(largest_label), "L".repeat(largest_label + 1)] {
                let association = AssetAssociation::new(asset.clone(), document.clone(), &label).unwrap();
                let encoded = encode(&association);
                assert_eq!(current_association_record_fits(&document, &label), encoded.len() <= MAX_CURRENT_ASSOCIATION_RECORD_BYTES);
                assert_eq!(decode(&encoded).unwrap(), association);
            }
            let largest = encode(&AssetAssociation::new(asset.clone(), document.clone(), &"L".repeat(largest_label)).unwrap());
            // Canonical hex records have odd byte length: the nearest values are limit-1 and limit+1.
            assert_eq!(largest.len(), MAX_CURRENT_ASSOCIATION_RECORD_BYTES - 1);
            let exact = largest.replacen("checksum\t", "checksum\t0", 1);
            assert_eq!(exact.len(), MAX_CURRENT_ASSOCIATION_RECORD_BYTES);
            assert!(decode(&exact).is_ok(), "existing checksum codec permits leading hex zero");
        }
    }
}
