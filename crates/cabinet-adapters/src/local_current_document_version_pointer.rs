use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use cabinet_domain::document::DocumentId;
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerDeletionPort, CurrentDocumentVersionPointerError,
    CurrentDocumentVersionPointerPort,
};

use crate::local_atomic_file::write_text_atomically;
use crate::local_reference_snapshot_io::read_bounded_text;
use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError;

const SCHEMA_HEADER: &str = "schema=1";
pub(crate) const MAX_CURRENT_POINTER_RECORD_BYTES: u64 = 4096;

pub(crate) fn current_pointer_record_fits(version: &VersionId) -> bool {
    version.as_str().len().checked_mul(2).and_then(|size| size.checked_add(18))
        .is_some_and(|size| size as u64 <= MAX_CURRENT_POINTER_RECORD_BYTES)
}

#[derive(Debug, Clone)]
pub struct LocalCurrentDocumentVersionPointer {
    root: PathBuf,
}

impl LocalCurrentDocumentVersionPointer {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn pointer_path(&self, workspace_id: &WorkspaceId, document_id: &DocumentId) -> PathBuf {
        self.root
            .join(hex_encode(workspace_id.as_str()))
            .join(hex_encode(document_id.as_str()))
            .join("current.pointer")
    }
}

impl CurrentDocumentVersionPointerPort for LocalCurrentDocumentVersionPointer {
    fn load_current_version(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        let path = self.pointer_path(workspace_id, document_id);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => return Err(CurrentDocumentVersionPointerError::CorruptedPointer),
            Ok(metadata) if metadata.is_file() => (),
            Ok(_) => return Err(CurrentDocumentVersionPointerError::StorageUnavailable),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(CurrentDocumentVersionPointerError::StorageUnavailable),
        }
        let text = read_bounded_text(&path, MAX_CURRENT_POINTER_RECORD_BYTES, CurrentAssetReferenceReaderError::StorageUnavailable)
            .map_err(|error| match error {
                CurrentAssetReferenceReaderError::StorageUnavailable => CurrentDocumentVersionPointerError::StorageUnavailable,
                _ => CurrentDocumentVersionPointerError::CorruptedPointer,
            })?;
        decode_pointer(&text).map(Some)
    }

    fn compare_and_set_current_version(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        expected: Option<&VersionId>,
        next: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        let current = self.load_current_version(workspace_id, document_id)?;
        if current.as_ref() != expected {
            return Err(CurrentDocumentVersionPointerError::Conflict);
        }
        if !current_pointer_record_fits(&next) {
            return Err(CurrentDocumentVersionPointerError::CorruptedPointer);
        }
        write_text_atomically(
            &self.pointer_path(workspace_id, document_id),
            format!("{SCHEMA_HEADER}\nversion={}\n", hex_encode(next.as_str())),
        )
        .map(|_| ())
        .map_err(|_| CurrentDocumentVersionPointerError::StorageUnavailable)
    }
}

impl CurrentDocumentVersionPointerDeletionPort for LocalCurrentDocumentVersionPointer {
    fn compare_and_delete_current_version(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        expected: &VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        let path = self.pointer_path(workspace_id, document_id);
        let current = self.load_current_version(workspace_id, document_id)?;
        if current.as_ref() != Some(expected) {
            return Err(CurrentDocumentVersionPointerError::Conflict);
        }
        fs::remove_file(path).map_err(|_| CurrentDocumentVersionPointerError::StorageUnavailable)
    }
}

fn decode_pointer(text: &str) -> Result<VersionId, CurrentDocumentVersionPointerError> {
    let mut lines = text.lines();
    if lines.next() != Some(SCHEMA_HEADER) {
        return Err(CurrentDocumentVersionPointerError::CorruptedPointer);
    }
    let encoded = lines
        .next()
        .and_then(|line| line.strip_prefix("version="))
        .ok_or(CurrentDocumentVersionPointerError::CorruptedPointer)?;
    if lines.next().is_some() {
        return Err(CurrentDocumentVersionPointerError::CorruptedPointer);
    }
    VersionId::new(&hex_decode(encoded)?)
        .map_err(|_| CurrentDocumentVersionPointerError::CorruptedPointer)
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_decode(value: &str) -> Result<String, CurrentDocumentVersionPointerError> {
    if value.len() % 2 != 0 {
        return Err(CurrentDocumentVersionPointerError::CorruptedPointer);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair)
                .map_err(|_| CurrentDocumentVersionPointerError::CorruptedPointer)?;
            u8::from_str_radix(pair, 16)
                .map_err(|_| CurrentDocumentVersionPointerError::CorruptedPointer)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| CurrentDocumentVersionPointerError::CorruptedPointer)
}

#[cfg(test)]
mod byte_budget_tests {
    use super::*;

    #[test]
    fn pointer_budget_matches_actual_codec_at_boundary_and_unicode() {
        for value in ["v".repeat(2038), "v".repeat(2039), "v".repeat(2040), "한".repeat(679) + "vv", "한".repeat(680)] {
            let version = VersionId::new(&value).unwrap();
            let text = format!("{SCHEMA_HEADER}\nversion={}\n", hex_encode(&value));
            assert_eq!(current_pointer_record_fits(&version), text.len() as u64 <= MAX_CURRENT_POINTER_RECORD_BYTES);
            if current_pointer_record_fits(&version) {
                assert_eq!(decode_pointer(&text).unwrap(), version);
            }
        }
    }
}
