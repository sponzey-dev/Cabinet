use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::collections::BTreeSet;

use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::version::{DocumentRevisionNumber, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_document_revision_projection::{
    CurrentDocumentRevisionProjection, CurrentDocumentRevisionProjectionError,
    CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionWriter,
};
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
};
use cabinet_ports::document_repository::{DocumentRepository, DocumentRepositoryError};

use crate::local_atomic_file::write_text_atomically;
use crate::local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT;
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_reference_snapshot_io::{validate_directories, read_bounded_text};
use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError;

pub const LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT: &str = "authoring-current";
pub const LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT: &str =
    "current-document-revision-projections";
const IDENTITY_SCHEMA_HEADER: &str = "schema=1";
pub(crate) const MAX_CURRENT_PROJECTION_IDENTITY_BYTES: u64 = 4096;

pub(crate) fn current_projection_identity_fits(version: &VersionId, revision: DocumentRevisionNumber) -> bool {
    version.as_str().len().checked_mul(2)
        .and_then(|size| size.checked_add(28 + revision.value().to_string().len()))
        .is_some_and(|size| size as u64 <= MAX_CURRENT_PROJECTION_IDENTITY_BYTES)
}

#[cfg(test)]
mod byte_budget_tests {
    use super::*;

    #[test]
    fn identity_budget_matches_actual_codec_and_revision_digits() {
        for revision in [1, 2, 10, u64::MAX] {
            for value in ["v".repeat(2023), "v".repeat(2024), "v".repeat(2025), "v".repeat(2033), "v".repeat(2034), "한".repeat(674) + "vv"] {
                let identity = StoredProjectionIdentity {
                    version_id: VersionId::new(&value).unwrap(),
                    revision_number: DocumentRevisionNumber::new(revision).unwrap(),
                };
                let text = encode_identity(&identity);
                assert_eq!(current_projection_identity_fits(&identity.version_id, identity.revision_number), text.len() as u64 <= MAX_CURRENT_PROJECTION_IDENTITY_BYTES);
                assert_eq!(decode_identity(&text).unwrap(), identity);
            }
        }
    }
}

/// Decodes the current projection identity without reading document body or version history.
/// A mismatched expected current version is incomplete projection evidence, not an empty document.
pub(crate) fn decode_current_projection_revision(
    text: &str,
    expected: &VersionId,
) -> Result<DocumentRevisionNumber, CurrentDocumentRevisionProjectionError> {
    let identity = decode_identity(text)?;
    if &identity.version_id != expected {
        return Err(CurrentDocumentRevisionProjectionError::StaleRevision);
    }
    Ok(identity.revision_number)
}

#[derive(Debug, Clone)]
pub struct LocalCurrentDocumentRevisionProjectionWriter {
    app_data_root: PathBuf,
    documents: LocalDocumentRepository,
    pointer: LocalCurrentDocumentVersionPointer,
    identity_root: PathBuf,
}

impl LocalCurrentDocumentRevisionProjectionWriter {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        Self {
            documents: LocalDocumentRepository::with_body_policy(
                app_data_root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
                body_policy,
            ),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            identity_root: app_data_root.join(LOCAL_CURRENT_DOCUMENT_REVISION_IDENTITY_ROOT),
            app_data_root,
        }
    }

    fn identity_path(&self, workspace_id: &WorkspaceId, document_id: &DocumentId) -> PathBuf {
        self.identity_root
            .join(hex_encode(workspace_id.as_str()))
            .join(hex_encode(document_id.as_str()))
            .join("current.projection")
    }

    fn ensure_authoritative_version(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
        version_id: &VersionId,
    ) -> Result<(), CurrentDocumentRevisionProjectionError> {
        let current = self
            .pointer
            .load_current_version(workspace_id, document_id)
            .map_err(map_pointer_error)?;
        if current.as_ref() == Some(version_id) {
            Ok(())
        } else {
            Err(CurrentDocumentRevisionProjectionError::StaleRevision)
        }
    }

    fn load_identity(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Option<StoredProjectionIdentity>, CurrentDocumentRevisionProjectionError> {
        let path = self.identity_path(workspace_id, document_id);
        validate_directories(&self.app_data_root, path.parent().expect("identity parent"))
            .map_err(|error| match error {
                cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => {
                    CurrentDocumentRevisionProjectionError::StorageUnavailable
                }
                _ => CurrentDocumentRevisionProjectionError::CorruptedProjection,
            })?;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
            }
            // A non-redirected occupied leaf remains unavailable storage, as before.
            // Restore compensation distinguishes this from corrupt identity evidence.
            Ok(_) => return Err(CurrentDocumentRevisionProjectionError::StorageUnavailable),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(CurrentDocumentRevisionProjectionError::StorageUnavailable),
        }
        let text = read_bounded_text(&path, MAX_CURRENT_PROJECTION_IDENTITY_BYTES, CurrentAssetReferenceReaderError::StorageUnavailable)
            .map_err(|error| match error {
                CurrentAssetReferenceReaderError::StorageUnavailable => CurrentDocumentRevisionProjectionError::StorageUnavailable,
                _ => CurrentDocumentRevisionProjectionError::CorruptedProjection,
            })?;
        decode_identity(&text).map(Some)
    }

    pub(crate) fn current_identity_storage_unavailable(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> bool {
        matches!(
            self.load_identity(workspace_id, document_id),
            Err(CurrentDocumentRevisionProjectionError::StorageUnavailable)
        )
    }

    /// Replaces only a failed restore's current projection with its durable previous version.
    /// The caller performs the final candidate-to-previous pointer CAS after all readbacks.
    pub(crate) fn restore_previous_after_failed_revision(
        &mut self,
        workspace_id: &WorkspaceId,
        failed_version: &VersionId,
        failed_revision: DocumentRevisionNumber,
        previous: CurrentDocumentRevisionProjection,
    ) -> Result<CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionError> {
        self.restore_previous_with_completion(workspace_id, failed_version, failed_revision, previous, |writer, workspace, projection| writer.complete_publication(workspace, projection))
    }

    fn restore_previous_with_completion(
        &mut self,
        workspace_id: &WorkspaceId,
        failed_version: &VersionId,
        failed_revision: DocumentRevisionNumber,
        previous: CurrentDocumentRevisionProjection,
        complete: impl FnOnce(&Self, &WorkspaceId, &CurrentDocumentRevisionProjection) -> Result<(), CurrentDocumentRevisionProjectionError>,
    ) -> Result<CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionError>
    {
        let document_id = previous.record().document_id().clone();
        if !current_projection_identity_fits(previous.version_id(), previous.revision_number()) {
            return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
        }
        self.ensure_authoritative_version(workspace_id, &document_id, failed_version)?;
        self.validate_publication_files(workspace_id, previous.record(), false)?;
        if previous.revision_number() >= failed_revision {
            return Err(CurrentDocumentRevisionProjectionError::RevisionConflict);
        }
        if let Some(stored) = self.load_identity(workspace_id, &document_id)? {
            let is_failed =
                stored.version_id == *failed_version && stored.revision_number == failed_revision;
            let is_previous = stored.version_id == *previous.version_id()
                && stored.revision_number == previous.revision_number();
            if !is_failed && !is_previous {
                return Err(CurrentDocumentRevisionProjectionError::RevisionConflict);
            }
        }
        let existing = self
            .documents
            .get_current_by_id(workspace_id, &document_id)
            .map_err(map_document_error)?;
        let previous = preserve_document_creation_time(previous, existing.as_ref())?;
        if let Some(record) = existing.as_ref() { self.validate_publication_files(workspace_id, record, false)?; }
        self.ensure_authoritative_version(workspace_id, &document_id, failed_version)?;
        let identity = StoredProjectionIdentity {
            version_id: previous.version_id().clone(),
            revision_number: previous.revision_number(),
        };
        let record = previous.record().clone();
        let app_root = self.app_data_root.clone();
        self.documents
            .put_current_with_removed_path_completion(workspace_id, record.clone(), |path| complete_removed_current_index(&app_root, path))
            .map_err(map_document_error)?;
        write_text_atomically(
            &self.identity_path(workspace_id, &document_id),
            encode_identity(&identity),
        )
        .map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)?;
        complete(self, workspace_id, &previous)?;
        self.ensure_authoritative_version(workspace_id, &document_id, failed_version)?;
        self.verify_publication(workspace_id, &previous)?;
        Ok(CurrentDocumentRevisionProjectionOutcome::Applied)
    }
}

impl LocalCurrentDocumentRevisionProjectionWriter {
    fn write_with_completion(
        &mut self,
        workspace_id: &WorkspaceId,
        projection: CurrentDocumentRevisionProjection,
        complete: impl FnOnce(&Self, &WorkspaceId, &CurrentDocumentRevisionProjection) -> Result<(), CurrentDocumentRevisionProjectionError>,
    ) -> Result<CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionError>
    {
        let document_id = projection.record().document_id().clone();
        if !current_projection_identity_fits(projection.version_id(), projection.revision_number()) {
            return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
        }
        self.ensure_authoritative_version(workspace_id, &document_id, projection.version_id())?;
        self.validate_publication_files(workspace_id, projection.record(), false)?;
        let existing = self
            .documents
            .get_current_by_id(workspace_id, &document_id)
            .map_err(map_document_error)?;
        let projection = preserve_document_creation_time(projection, existing.as_ref())?;
        if let Some(record) = existing.as_ref() {
            self.validate_publication_files(workspace_id, record, false)?;
        }

        if let Some(stored) = self.load_identity(workspace_id, &document_id)? {
            match stored.revision_number.cmp(&projection.revision_number()) {
                std::cmp::Ordering::Greater => {
                    return Err(CurrentDocumentRevisionProjectionError::StaleRevision);
                }
                std::cmp::Ordering::Equal if stored.version_id != *projection.version_id() => {
                    return Err(CurrentDocumentRevisionProjectionError::RevisionConflict);
                }
                std::cmp::Ordering::Equal => {
                    let current = self
                        .documents
                        .get_current_by_id(workspace_id, &document_id)
                        .map_err(map_document_error)?
                        .ok_or(CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
                    if &current == projection.record() {
                        complete(self, workspace_id, &projection)?;
                        self.ensure_authoritative_version(workspace_id, &document_id, projection.version_id())?;
                        self.verify_publication(workspace_id, &projection)?;
                        return Ok(CurrentDocumentRevisionProjectionOutcome::AlreadyCurrent);
                    }
                    return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
                }
                std::cmp::Ordering::Less => {}
            }
        }

        // Recheck immediately before publishing the projection to narrow stale worker races.
        self.ensure_authoritative_version(workspace_id, &document_id, projection.version_id())?;
        let identity = StoredProjectionIdentity {
            version_id: projection.version_id().clone(),
            revision_number: projection.revision_number(),
        };
        let app_root = self.app_data_root.clone();
        self.documents
            .put_current_with_removed_path_completion(workspace_id, projection.record().clone(), |path| complete_removed_current_index(&app_root, path))
            .map_err(map_document_error)?;
        write_text_atomically(
            &self.identity_path(workspace_id, &document_id),
            encode_identity(&identity),
        )
        .map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)?;
        complete(self, workspace_id, &projection)?;
        self.ensure_authoritative_version(workspace_id, &document_id, projection.version_id())?;
        self.verify_publication(workspace_id, &projection)?;
        Ok(CurrentDocumentRevisionProjectionOutcome::Applied)
    }

    fn publication_paths(&self, workspace: &WorkspaceId, record: &cabinet_ports::document_repository::CurrentDocumentRecord) -> Vec<PathBuf> {
        let mut paths = self.documents.current_publication_paths(workspace, record).to_vec();
        paths.push(self.identity_path(workspace, record.document_id()));
        paths
    }

    fn validate_publication_files(&self, workspace: &WorkspaceId, record: &cabinet_ports::document_repository::CurrentDocumentRecord, require_present: bool) -> Result<(), CurrentDocumentRevisionProjectionError> {
        if self.app_data_root.as_os_str().is_empty() { return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection); }
        for path in self.publication_paths(workspace, record) {
            validate_directories(&self.app_data_root, path.parent().ok_or(CurrentDocumentRevisionProjectionError::CorruptedProjection)?).map_err(map_publication_namespace_error)?;
            let is_identity = path == self.identity_path(workspace, record.document_id());
            match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
                // Preserve the identity leaf's unavailable-storage compensation contract.
                Ok(metadata) if is_identity && !metadata.file_type().is_symlink() => return Err(CurrentDocumentRevisionProjectionError::StorageUnavailable),
                Ok(_) => return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection),
                Err(error) if error.kind() == ErrorKind::NotFound && !require_present => (),
                Err(_) => return Err(CurrentDocumentRevisionProjectionError::StorageUnavailable),
            }
        }
        Ok(())
    }

    fn complete_publication_directories_with(&self, workspace: &WorkspaceId, projection: &CurrentDocumentRevisionProjection, mut sync: impl FnMut(&Path) -> Result<(), CurrentDocumentRevisionProjectionError>) -> Result<(), CurrentDocumentRevisionProjectionError> {
        self.validate_publication_files(workspace, projection.record(), true)?;
        let mut directories = BTreeSet::new();
        for path in self.publication_paths(workspace, projection.record()) {
            let mut directory = path.parent().ok_or(CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
            loop {
                if directory.strip_prefix(&self.app_data_root).is_err() { return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection); }
                directories.insert(directory.to_path_buf());
                if directory == self.app_data_root { break; }
                directory = directory.parent().ok_or(CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
            }
        }
        let mut directories = directories.into_iter().collect::<Vec<_>>();
        directories.sort_by_key(|directory| std::cmp::Reverse(directory.components().count()));
        for directory in directories {
            validate_directories(&self.app_data_root, &directory).map_err(map_publication_namespace_error)?;
            sync(&directory)?;
            validate_directories(&self.app_data_root, &directory).map_err(map_publication_namespace_error)?;
        }
        self.validate_publication_files(workspace, projection.record(), true)
    }

    fn complete_publication(&self, workspace: &WorkspaceId, projection: &CurrentDocumentRevisionProjection) -> Result<(), CurrentDocumentRevisionProjectionError> {
        #[cfg(target_os = "macos")]
        {
            let mut files = Vec::new();
            self.complete_publication_directories_with(workspace, projection, |directory| {
                files.push(fs::File::open(directory).map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)?);
                Ok(())
            })?;
            crate::local_atomic_file::sync_publication_directory_chain(&files).map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)?;
            self.validate_publication_files(workspace, projection.record(), true)
        }
        #[cfg(not(target_os = "macos"))]
        { self.complete_publication_directories_with(workspace, projection, |directory| {
            fs::File::open(directory).and_then(|file| file.sync_all()).map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)
        }) }
    }

    fn verify_publication(
        &self,
        workspace: &WorkspaceId,
        projection: &CurrentDocumentRevisionProjection,
    ) -> Result<(), CurrentDocumentRevisionProjectionError> {
        let expected = StoredProjectionIdentity {
            version_id: projection.version_id().clone(),
            revision_number: projection.revision_number(),
        };
        self.validate_publication_files(workspace, projection.record(), true)?;
        if self.load_identity(workspace, projection.record().document_id())?.as_ref() != Some(&expected) {
            return Err(CurrentDocumentRevisionProjectionError::RevisionConflict);
        }
        let by_id = self.documents.get_current_by_id(workspace, projection.record().document_id()).map_err(map_document_error)?;
        if by_id.as_ref() != Some(projection.record()) {
            return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
        }
        self.documents.verify_current_path_identity(workspace, projection.record()).map_err(map_document_error)?;
        Ok(())
    }
}

impl CurrentDocumentRevisionProjectionWriter for LocalCurrentDocumentRevisionProjectionWriter {
    fn write_current_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        projection: CurrentDocumentRevisionProjection,
    ) -> Result<CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionError> {
        self.write_with_completion(workspace_id, projection, |writer, workspace, projection| writer.complete_publication(workspace, projection))
    }
}

#[cfg(test)]
mod publication_completion_tests {
    use super::*;
    use cabinet_domain::document::{DocumentBody, DocumentMetadata, DocumentPath, DocumentTitle};
    use cabinet_domain::version::CurrentDocumentSnapshot;
    use cabinet_ports::document_repository::CurrentDocumentRecord;
    use std::cell::Cell;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn fixture() -> (Fixture, LocalCurrentDocumentRevisionProjectionWriter, WorkspaceId, CurrentDocumentRevisionProjection) {
        let root = Fixture(std::env::temp_dir().join(format!("cabinet-current-publication-{}", uuid::Uuid::new_v4())));
        let policy = DocumentBodyPolicy::new(65_536).unwrap();
        let workspace = WorkspaceId::new("workspace").unwrap();
        let document = DocumentId::new("document").unwrap();
        let version = VersionId::new("version-1").unwrap();
        let mut pointer = LocalCurrentDocumentVersionPointer::new(root.0.join(LOCAL_DOCUMENT_POINTER_ROOT));
        pointer.compare_and_set_current_version(&workspace, &document, None, version.clone()).unwrap();
        let body = DocumentBody::new("# 제목\n보존할 본문", policy).unwrap();
        let record = CurrentDocumentRecord::new(
            DocumentMetadata::new(document.clone(), DocumentTitle::from_markdown_body(&body), DocumentPath::new("notes/document.md").unwrap()).unwrap(),
            CurrentDocumentSnapshot::new(document, body),
        ).unwrap();
        let projection = CurrentDocumentRevisionProjection::new(record, version, DocumentRevisionNumber::new(1).unwrap());
        let writer = LocalCurrentDocumentRevisionProjectionWriter::new(root.0.clone(), policy);
        (root, writer, workspace, projection)
    }

    #[test]
    fn fresh_and_existing_completion_failure_is_not_success_and_retry_preserves_record() {
        for existing in [false, true] {
            let (_root, mut writer, workspace, projection) = fixture();
            if existing { writer.write_current_projection(&workspace, projection.clone()).unwrap(); }
            let called = Cell::new(false);
            let result = writer.write_with_completion(&workspace, projection.clone(), |_, _, _| {
                called.set(true);
                Err(CurrentDocumentRevisionProjectionError::StorageUnavailable)
            });
            assert_eq!((result.err(), called.get()), (Some(CurrentDocumentRevisionProjectionError::StorageUnavailable), true));
            assert_eq!(writer.documents.get_current_by_id(&workspace, projection.record().document_id()).unwrap().as_ref(), Some(projection.record()));
            let mut reopened = LocalCurrentDocumentRevisionProjectionWriter::new(writer.app_data_root.clone(), DocumentBodyPolicy::new(65_536).unwrap());
            assert_eq!(reopened.write_current_projection(&workspace, projection).unwrap(), CurrentDocumentRevisionProjectionOutcome::AlreadyCurrent);
        }
    }

    #[test]
    fn owned_directory_chain_covers_all_publication_paths_and_each_failure_preserves_bytes() {
        let (root, mut writer, workspace, projection) = fixture();
        writer.write_current_projection(&workspace, projection.clone()).unwrap();
        let paths = writer.publication_paths(&workspace, projection.record());
        let before = paths.iter().map(|path| fs::read(path).unwrap()).collect::<Vec<_>>();
        let mut visited = Vec::new();
        writer.complete_publication_directories_with(&workspace, &projection, |directory| {
            fs::File::open(directory).unwrap().sync_all().unwrap();
            visited.push(directory.to_path_buf());
            Ok(())
        }).unwrap();
        assert_eq!(visited.last(), Some(&root.0));
        assert_eq!(visited.iter().collect::<BTreeSet<_>>().len(), visited.len());
        for path in &paths {
            let mut directory = path.parent().unwrap();
            loop {
                assert!(visited.iter().any(|path| path == directory));
                if directory == root.0 { break; }
                directory = directory.parent().unwrap();
            }
        }
        assert!(visited.iter().all(|path| path.starts_with(&root.0)));
        for fail_at in 0..visited.len() {
            let mut calls = 0;
            let result = writer.complete_publication_directories_with(&workspace, &projection, |_| {
                calls += 1;
                if calls == fail_at + 1 { Err(CurrentDocumentRevisionProjectionError::StorageUnavailable) } else { Ok(()) }
            });
            assert_eq!(result, Err(CurrentDocumentRevisionProjectionError::StorageUnavailable));
            assert_eq!(calls, fail_at + 1);
            assert_eq!(paths.iter().map(|path| fs::read(path).unwrap()).collect::<Vec<_>>(), before);
        }
    }

    #[test]
    fn old_index_completion_failure_keeps_old_metadata_for_missing_index_retry() {
        let (root, mut writer, workspace, projection) = fixture();
        writer.write_current_projection(&workspace, projection.clone()).unwrap();
        let old = projection.record();
        let replacement = CurrentDocumentRecord::new(
            DocumentMetadata::new(old.document_id().clone(), old.metadata().title().clone(), DocumentPath::new("other/new.md").unwrap()).unwrap(),
            CurrentDocumentSnapshot::new(old.document_id().clone(), old.body().clone()),
        ).unwrap();
        let old_paths = writer.documents.current_publication_paths(&workspace, old);
        let before = fs::read(&old_paths[0]).unwrap();
        let called = Cell::new(false);
        let result = writer.documents.put_current_with_removed_path_completion(&workspace, replacement.clone(), |_| {
            called.set(true);
            Err(DocumentRepositoryError::StorageUnavailable)
        });
        assert_eq!((result.err(), called.get()), (Some(DocumentRepositoryError::StorageUnavailable), true));
        assert!(!old_paths[2].exists());
        assert_eq!(fs::read(&old_paths[0]).unwrap(), before);
        assert_eq!(writer.documents.get_current_by_id(&workspace, old.document_id()).unwrap().as_ref(), Some(old));
        let mut reopened = LocalDocumentRepository::with_body_policy(root.0.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT), DocumentBodyPolicy::new(65_536).unwrap());
        called.set(false);
        reopened.put_current_with_removed_path_completion(&workspace, replacement.clone(), |path| {
            called.set(true);
            assert_eq!(path, old_paths[2]);
            complete_removed_current_index(&root.0, path)
        }).unwrap();
        assert!(called.get());
        assert_eq!(reopened.get_current_by_path(&workspace, replacement.path()).unwrap().as_ref(), Some(&replacement));
        assert!(!old_paths[2].exists());
    }

    #[cfg(unix)]
    #[test]
    fn redirected_current_body_is_rejected_before_first_publication() {
        let (root, mut writer, workspace, projection) = fixture();
        let paths = writer.documents.current_publication_paths(&workspace, projection.record());
        fs::create_dir_all(paths[1].parent().unwrap()).unwrap();
        let preserved = root.0.join("synthetic-preserved-body");
        fs::write(&preserved, b"preserved").unwrap();
        std::os::unix::fs::symlink(&preserved, &paths[1]).unwrap();
        assert_eq!(writer.write_current_projection(&workspace, projection.clone()), Err(CurrentDocumentRevisionProjectionError::CorruptedProjection));
        assert_eq!(fs::read(preserved).unwrap(), b"preserved");
        assert!(!paths[0].exists());
        assert!(!paths[2].exists());
        assert!(!writer.identity_path(&workspace, projection.record().document_id()).exists());
    }

    #[test]
    fn compensation_publication_error_and_existing_retry_are_not_success() {
        for existing in [false, true] {
            let (_root, mut writer, workspace, previous) = fixture();
            writer.write_current_projection(&workspace, previous.clone()).unwrap();
            let failed = VersionId::new("version-2").unwrap();
            let revision = DocumentRevisionNumber::new(2).unwrap();
            writer.pointer.compare_and_set_current_version(&workspace, previous.record().document_id(), Some(previous.version_id()), failed.clone()).unwrap();
            writer.write_current_projection(&workspace, CurrentDocumentRevisionProjection::new(previous.record().clone(), failed.clone(), revision)).unwrap();
            if existing { writer.restore_previous_after_failed_revision(&workspace, &failed, revision, previous.clone()).unwrap(); }
            let called = Cell::new(false);
            let result = writer.restore_previous_with_completion(&workspace, &failed, revision, previous.clone(), |_, _, _| {
                called.set(true);
                Err(CurrentDocumentRevisionProjectionError::StorageUnavailable)
            });
            assert_eq!((result.err(), called.get()), (Some(CurrentDocumentRevisionProjectionError::StorageUnavailable), true));
            assert_eq!(writer.pointer.load_current_version(&workspace, previous.record().document_id()).unwrap(), Some(failed.clone()));
            let mut reopened = LocalCurrentDocumentRevisionProjectionWriter::new(writer.app_data_root.clone(), DocumentBodyPolicy::new(65_536).unwrap());
            reopened.restore_previous_after_failed_revision(&workspace, &failed, revision, previous).unwrap();
        }
    }

    #[test]
    fn compensation_publication_drift_preserves_newer_identity() {
        let (_root, mut writer, workspace, previous) = fixture();
        writer.write_current_projection(&workspace, previous.clone()).unwrap();
        let failed = VersionId::new("version-2").unwrap();
        let revision = DocumentRevisionNumber::new(2).unwrap();
        writer.pointer.compare_and_set_current_version(&workspace, previous.record().document_id(), Some(previous.version_id()), failed.clone()).unwrap();
        writer.write_current_projection(&workspace, CurrentDocumentRevisionProjection::new(previous.record().clone(), failed.clone(), revision)).unwrap();
        let path = writer.identity_path(&workspace, previous.record().document_id());
        let newer = encode_identity(&StoredProjectionIdentity { version_id: VersionId::new("version-3").unwrap(), revision_number: DocumentRevisionNumber::new(3).unwrap() });
        let called = Cell::new(false);
        let result = writer.restore_previous_with_completion(&workspace, &failed, revision, previous, |_, _, _| {
            called.set(true);
            fs::write(&path, &newer).unwrap();
            Ok(())
        });
        assert_eq!((result.err(), called.get()), (Some(CurrentDocumentRevisionProjectionError::RevisionConflict), true));
        assert_eq!(fs::read_to_string(path).unwrap(), newer);
    }

    #[test]
    #[cfg(target_os = "macos")]
    #[ignore = "explicit development-only stage diagnostic; not a performance acceptance gate"]
    fn current_publication_stage_diagnostic() {
        use std::time::Instant;
        const WARMUP: usize = 20;
        const SAMPLES: usize = 200;
        let mut measurements = Vec::with_capacity(SAMPLES);
        for iteration in 0..WARMUP + SAMPLES {
            let (_root, mut writer, workspace, projection) = fixture();
            // Pointer setup and fixture teardown are outside this diagnostic.
            // Every measured request publishes a fresh current projection.
            let started = Instant::now();
            let mut stages = [0_u128; 5];
            let outcome = writer.write_with_completion(&workspace, projection, |writer, workspace, projection| {
                stages[0] = started.elapsed().as_micros();
                let phase = Instant::now();
                let mut files = Vec::new();
                writer.complete_publication_directories_with(workspace, projection, |directory| {
                    files.push(fs::File::open(directory).map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)?);
                    Ok(())
                })?;
                stages[1] = phase.elapsed().as_micros();
                let phase = Instant::now();
                crate::local_atomic_file::sync_publication_directory_chain(&files).map_err(|_| CurrentDocumentRevisionProjectionError::StorageUnavailable)?;
                stages[2] = phase.elapsed().as_micros();
                let phase = Instant::now();
                writer.validate_publication_files(workspace, projection.record(), true)?;
                stages[3] = phase.elapsed().as_micros();
                stages[4] = started.elapsed().as_micros();
                Ok(())
            }).unwrap();
            assert_eq!(outcome, CurrentDocumentRevisionProjectionOutcome::Applied);
            let total = started.elapsed().as_micros();
            stages[4] = total - stages[4];
            if iteration >= WARMUP { measurements.push((stages, total)); }
        }
        for (index, name) in ["pre_completion", "directory_collection", "directory_sync", "post_sync_namespace", "guard_readback"].into_iter().enumerate() {
            let mut values = measurements.iter().map(|(stages, _)| stages[index]).collect::<Vec<_>>();
            values.sort_unstable();
            eprintln!("DEV current.publication.stage stage={name} median_us={} p95_us={} max_us={} samples={SAMPLES} warmup={WARMUP}", values[SAMPLES / 2], values[(SAMPLES * 95).div_ceil(100) - 1], values[SAMPLES - 1]);
        }
        let mut total = measurements.iter().map(|(_, total)| *total).collect::<Vec<_>>();
        total.sort_unstable();
        eprintln!("DEV current.publication.total median_us={} p95_us={} max_us={} samples={SAMPLES} warmup={WARMUP} build=debug fixture=fresh-current pointer_setup=excluded", total[SAMPLES / 2], total[(SAMPLES * 95).div_ceil(100) - 1], total[SAMPLES - 1]);
    }

    #[test]
    fn path_identity_readback_does_not_reload_body_and_rejects_wrong_mapping() {
        let (_root, mut writer, workspace, projection) = fixture();
        writer.write_current_projection(&workspace, projection.clone()).unwrap();
        let record = projection.record();
        let paths = writer.documents.current_publication_paths(&workspace, record);
        let body = fs::read(&paths[1]).unwrap();
        fs::remove_file(&paths[1]).unwrap();
        // The caller verifies the by-id snapshot separately. Path mapping must
        // not perform a second body read; this is not a current-existence query.
        assert!(writer.documents.get_current_by_id(&workspace, record.document_id()).is_err());
        assert!(writer.verify_publication(&workspace, &projection).is_err());
        assert_eq!(writer.documents.verify_current_path_identity(&workspace, record), Ok(()));
        fs::write(&paths[1], body).unwrap();
        fs::write(&paths[2], format!(" \n{}\n ", record.document_id().as_str())).unwrap();
        assert_eq!(writer.documents.verify_current_path_identity(&workspace, record), Ok(()));
        assert_eq!(writer.verify_publication(&workspace, &projection), Ok(()));
        fs::write(&paths[2], "other-document\n").unwrap();
        let before = fs::read(&paths[2]).unwrap();
        assert_eq!(writer.documents.verify_current_path_identity(&workspace, record), Err(DocumentRepositoryError::CorruptedMetadata));
        assert_eq!(writer.verify_publication(&workspace, &projection), Err(CurrentDocumentRevisionProjectionError::CorruptedProjection));
        assert_eq!(fs::read(&paths[2]).unwrap(), before);
    }

    #[test]
    fn completion_identity_drift_is_not_success_and_preserves_replacement() {
        for existing in [false, true] {
            let (_root, mut writer, workspace, projection) = fixture();
            if existing { writer.write_current_projection(&workspace, projection.clone()).unwrap(); }
            let path = writer.identity_path(&workspace, projection.record().document_id());
            let newer = encode_identity(&StoredProjectionIdentity { version_id: VersionId::new("version-2").unwrap(), revision_number: DocumentRevisionNumber::new(2).unwrap() });
            let called = Cell::new(false);
            let result = writer.write_with_completion(&workspace, projection, |_, _, _| {
                called.set(true);
                fs::write(&path, &newer).unwrap();
                Ok(())
            });
            assert_eq!((result.err(), called.get()), (Some(CurrentDocumentRevisionProjectionError::RevisionConflict), true));
            assert_eq!(fs::read_to_string(path).unwrap(), newer);
        }
    }
}

fn map_publication_namespace_error(error: CurrentAssetReferenceReaderError) -> CurrentDocumentRevisionProjectionError {
    match error {
        CurrentAssetReferenceReaderError::StorageUnavailable => CurrentDocumentRevisionProjectionError::StorageUnavailable,
        _ => CurrentDocumentRevisionProjectionError::CorruptedProjection,
    }
}

fn complete_removed_current_index(root: &Path, path: &Path) -> Result<(), DocumentRepositoryError> {
    let parent = path.parent().ok_or(DocumentRepositoryError::CorruptedMetadata)?;
    validate_directories(root, parent).map_err(|_| DocumentRepositoryError::CorruptedMetadata)?;
    match fs::symlink_metadata(parent) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => (),
        _ => return Err(DocumentRepositoryError::StorageUnavailable),
    }
    fs::File::open(parent).and_then(|file| file.sync_all()).map_err(|_| DocumentRepositoryError::StorageUnavailable)?;
    validate_directories(root, parent).map_err(|_| DocumentRepositoryError::CorruptedMetadata)?;
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        _ => Err(DocumentRepositoryError::CorruptedMetadata),
    }
}

fn preserve_document_creation_time(
    projection: CurrentDocumentRevisionProjection,
    existing: Option<&cabinet_ports::document_repository::CurrentDocumentRecord>,
) -> Result<CurrentDocumentRevisionProjection, CurrentDocumentRevisionProjectionError> {
    let version_id = projection.version_id().clone();
    let revision_number = projection.revision_number();
    let mut record = projection.into_record();
    match (
        existing.and_then(|current| current.created_at_epoch_ms()),
        record.created_at_epoch_ms(),
    ) {
        (Some(current), Some(incoming)) if current != incoming => {
            return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
        }
        (Some(current), None) => {
            record = record
                .with_created_at_epoch_ms(current)
                .map_err(|_| CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
        }
        _ => {}
    }
    Ok(CurrentDocumentRevisionProjection::new(
        record,
        version_id,
        revision_number,
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StoredProjectionIdentity {
    version_id: VersionId,
    revision_number: DocumentRevisionNumber,
}

fn encode_identity(identity: &StoredProjectionIdentity) -> String {
    format!(
        "{IDENTITY_SCHEMA_HEADER}\nversion={}\nrevision={}\n",
        hex_encode(identity.version_id.as_str()),
        identity.revision_number.value()
    )
}

fn decode_identity(
    text: &str,
) -> Result<StoredProjectionIdentity, CurrentDocumentRevisionProjectionError> {
    let mut lines = text.lines();
    if lines.next() != Some(IDENTITY_SCHEMA_HEADER) {
        return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
    }
    let version = lines
        .next()
        .and_then(|line| line.strip_prefix("version="))
        .ok_or(CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
    let revision = lines
        .next()
        .and_then(|line| line.strip_prefix("revision="))
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
    if lines.next().is_some() {
        return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
    }
    Ok(StoredProjectionIdentity {
        version_id: VersionId::new(&hex_decode(version)?)
            .map_err(|_| CurrentDocumentRevisionProjectionError::CorruptedProjection)?,
        revision_number: DocumentRevisionNumber::new(revision)
            .map_err(|_| CurrentDocumentRevisionProjectionError::CorruptedProjection)?,
    })
}

const fn map_pointer_error(
    error: CurrentDocumentVersionPointerError,
) -> CurrentDocumentRevisionProjectionError {
    match error {
        CurrentDocumentVersionPointerError::StorageUnavailable => {
            CurrentDocumentRevisionProjectionError::StorageUnavailable
        }
        CurrentDocumentVersionPointerError::Conflict
        | CurrentDocumentVersionPointerError::CorruptedPointer => {
            CurrentDocumentRevisionProjectionError::CorruptedProjection
        }
    }
}

const fn map_document_error(
    error: DocumentRepositoryError,
) -> CurrentDocumentRevisionProjectionError {
    match error {
        DocumentRepositoryError::StorageUnavailable => {
            CurrentDocumentRevisionProjectionError::StorageUnavailable
        }
        DocumentRepositoryError::Conflict => {
            CurrentDocumentRevisionProjectionError::RevisionConflict
        }
        DocumentRepositoryError::MismatchedDocumentIdentity
        | DocumentRepositoryError::CorruptedMetadata => {
            CurrentDocumentRevisionProjectionError::CorruptedProjection
        }
    }
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_decode(value: &str) -> Result<String, CurrentDocumentRevisionProjectionError> {
    if value.len() % 2 != 0 {
        return Err(CurrentDocumentRevisionProjectionError::CorruptedProjection);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair)
                .map_err(|_| CurrentDocumentRevisionProjectionError::CorruptedProjection)?;
            u8::from_str_radix(pair, 16)
                .map_err(|_| CurrentDocumentRevisionProjectionError::CorruptedProjection)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes)
        .map_err(|_| CurrentDocumentRevisionProjectionError::CorruptedProjection)
}
