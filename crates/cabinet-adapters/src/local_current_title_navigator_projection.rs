//! Current title queries over the lifecycle-maintained link catalog. Reads only bounded
//! index/metadata/pointer files; it never enumerates document bodies or version history.
use std::{collections::HashSet, fs, path::PathBuf};

use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::{
    current_asset_reference_reader::CurrentAssetReferenceReaderError as ReadError,
    current_document_version::CurrentDocumentVersionPointerPort,
    document_navigator::{
        DocumentNavigatorItem, DocumentNavigatorPage, DocumentNavigatorProjectionError as Error,
        DocumentNavigatorProjectionPort, DocumentNavigatorProjectionQuery, NavigatorViewKind,
    },
};

use crate::{
    durable_document_link_catalog::decode,
    local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT,
    local_current_document_version_pointer::LocalCurrentDocumentVersionPointer,
    local_document_repository::{encode_path_segment, validate_current_metadata_identity},
    local_reference_snapshot_io::{read_bounded_text, validate_directories, validate_regular_file},
};

const RECORD_MAX_BYTES: u64 = 16 * 1024;

#[derive(Debug, Clone)]
pub struct LocalCurrentTitleNavigatorProjection {
    root: PathBuf,
    capacity: usize,
    index_max_bytes: u64,
}

impl LocalCurrentTitleNavigatorProjection {
    pub fn new(root: PathBuf, capacity: usize) -> Result<Self, Error> {
        if root.as_os_str().is_empty() || capacity == 0 {
            return Err(Error::InvalidQuery);
        }
        let index_max_bytes = u64::try_from(capacity)
            .ok()
            .and_then(|n| n.checked_mul(RECORD_MAX_BYTES))
            .and_then(|n| n.checked_add(128))
            .ok_or(Error::InvalidQuery)?;
        Ok(Self {
            root,
            capacity,
            index_max_bytes,
        })
    }
}

impl DocumentNavigatorProjectionPort for LocalCurrentTitleNavigatorProjection {
    fn load_navigator_page(
        &self,
        workspace: &WorkspaceId,
        query: &DocumentNavigatorProjectionQuery,
    ) -> Result<DocumentNavigatorPage, Error> {
        if query.view() != NavigatorViewKind::Tree {
            return Err(Error::InvalidQuery);
        }
        let catalog = self
            .root
            .join("document-link-catalog")
            .join(format!("{}.snapshot", hex(workspace.as_str())));
        validate_directories(&self.root, catalog.parent().unwrap()).map_err(map_read)?;
        match fs::symlink_metadata(&catalog) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let current = self
                    .root
                    .join("authoring-current")
                    .join(encode_path_segment(workspace.as_str()))
                    .join("documents/by-id");
                validate_directories(&self.root, &current).map_err(map_read)?;
                return match fs::read_dir(current) {
                    Ok(mut entries) => {
                        if entries.next().is_none() {
                            Ok(DocumentNavigatorPage::empty(false))
                        } else {
                            Err(Error::StorageUnavailable)
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        Ok(DocumentNavigatorPage::empty(false))
                    }
                    _ => Err(Error::StorageUnavailable),
                };
            }
            Err(_) => return Err(Error::StorageUnavailable),
            Ok(_) => (),
        }
        let text = read_bounded_text(&catalog, self.index_max_bytes, ReadError::CorruptedSource)
            .map_err(map_read)?;
        let mut records = decode(&text).map_err(|_| Error::CorruptedProjection)?;
        if records.len() > self.capacity {
            return Err(Error::CorruptedProjection);
        }
        let mut identities = HashSet::new();
        if records
            .iter()
            .any(|record| !identities.insert(record.document_id().as_str()))
        {
            return Err(Error::CorruptedProjection);
        }
        records.sort_by(|a, b| {
            a.path()
                .as_str()
                .cmp(b.path().as_str())
                .then_with(|| a.document_id().as_str().cmp(b.document_id().as_str()))
        });
        let mut items = Vec::new();
        let mut matched = 0u32;
        for record in records {
            if query
                .filter()
                .is_some_and(|filter| !record.title().as_str().to_lowercase().contains(filter))
            {
                continue;
            }
            let document = self
                .root
                .join("authoring-current")
                .join(encode_path_segment(workspace.as_str()))
                .join("documents/by-id")
                .join(encode_path_segment(record.document_id().as_str()));
            validate_directories(&self.root, &document).map_err(map_read)?;
            match fs::symlink_metadata(&document) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return Err(Error::StorageUnavailable),
                Ok(_) => (),
            }
            let metadata = read_bounded_text(
                &document.join("metadata.txt"),
                RECORD_MAX_BYTES,
                ReadError::CorruptedSource,
            )
            .map_err(map_read)?;
            validate_current_metadata_identity(&metadata, record.document_id())
                .map_err(|_| Error::CorruptedProjection)?;
            let field = |name: &str| metadata.lines().find_map(|line| line.strip_prefix(name));
            if field("title=") != Some(record.title().as_str())
                || field("path=") != Some(record.path().as_str())
            {
                return Err(Error::CorruptedProjection);
            }
            validate_regular_file(&document.join("body.md"), ReadError::CorruptedSource)
                .map_err(map_read)?;
            let pointer = self
                .root
                .join(LOCAL_DOCUMENT_POINTER_ROOT)
                .join(hex(workspace.as_str()))
                .join(hex(record.document_id().as_str()))
                .join("current.pointer");
            validate_directories(&self.root, pointer.parent().unwrap()).map_err(map_read)?;
            read_bounded_text(&pointer, RECORD_MAX_BYTES, ReadError::CorruptedSource)
                .map_err(map_read)?;
            if LocalCurrentDocumentVersionPointer::new(self.root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(workspace, record.document_id())
                .map_err(|_| Error::CorruptedProjection)?
                .is_none()
            {
                return Err(Error::CorruptedProjection);
            }
            if matched < query.offset() {
                matched += 1;
                continue;
            }
            if items.len() == usize::from(query.limit()) {
                return Ok(DocumentNavigatorPage::new(
                    items,
                    Some(query.offset().saturating_add(u32::from(query.limit()))),
                    false,
                ));
            }
            items.push(DocumentNavigatorItem::new(
                record.document_id().clone(),
                record.title().clone(),
                record.path().clone(),
                Vec::new(),
                Vec::new(),
                false,
                u64::from(matched),
            )?);
            matched += 1;
        }
        Ok(DocumentNavigatorPage::new(items, None, false))
    }
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn map_read(error: ReadError) -> Error {
    if error == ReadError::StorageUnavailable {
        Error::StorageUnavailable
    } else {
        Error::CorruptedProjection
    }
}
