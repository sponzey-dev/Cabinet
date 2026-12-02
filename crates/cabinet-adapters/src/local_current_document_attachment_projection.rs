use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cabinet_domain::asset::{AssetAssociation, AssetId, AssetReference};
use cabinet_domain::document::DocumentId;
use cabinet_domain::version::DocumentRevisionNumber;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::{
    AssetAssociationCatalog, AssetAssociationCatalogError,
};
use cabinet_ports::current_document_attachment_projection::{
    CurrentDocumentAttachmentProjectionError, CurrentDocumentAttachmentProjectionOutcome,
    CurrentDocumentAttachmentProjectionRequest, CurrentDocumentAttachmentProjectionWriter,
};
use serde::{Deserialize, Serialize};

use crate::durable_asset_association_catalog::{
    DurableAssetAssociationCatalog, current_association_record_fits,
};
use crate::local_atomic_file::write_text_atomically;
use crate::local_reference_snapshot_io::validate_directories;

pub const LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT: &str =
    "current-document-attachment-projections";
pub const LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE: &str = "current.json";

const PROJECTION_SCHEMA_VERSION: u32 = 1;
/// Capacity of the durable current attachment projection; writers preflight before commit.
pub const MAX_DOCUMENT_ATTACHMENTS: usize = 500;
pub(crate) const MAX_CURRENT_ATTACHMENT_MARKER_BYTES: usize = 1024 * 1024;

#[derive(Serialize)]
struct MarkerCapacityView<'a> {
    schema_version: u32,
    state: MarkerState,
    revision_number: u64,
    references: Vec<ReferenceCapacityView<'a>>,
}

#[derive(Serialize)]
struct ReferenceCapacityView<'a> {
    asset_id: &'a str,
    label: &'a str,
}

struct MarkerByteBudget(usize);
impl std::io::Write for MarkerByteBudget {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.checked_sub(bytes.len())
            .ok_or_else(|| std::io::Error::other("marker_byte_limit"))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

/// Pure preflight of the exact codec used by both Applying and Ready markers.
/// Applying is the larger envelope, and must also remain restart-readable.
pub(crate) fn validate_current_attachment_storage(
    document: &DocumentId,
    revision: DocumentRevisionNumber,
    references: &[AssetReference],
) -> Result<(), CurrentDocumentAttachmentProjectionError> {
    validate_attachment_envelope(document, revision, references, MarkerState::Applying)
}

fn validate_attachment_envelope(
    document: &DocumentId,
    revision: DocumentRevisionNumber,
    references: &[AssetReference],
    state: MarkerState,
) -> Result<(), CurrentDocumentAttachmentProjectionError> {
    if references.len() > MAX_DOCUMENT_ATTACHMENTS
        || references.iter().any(|reference| !current_association_record_fits(document, reference.label()))
    {
        return Err(CurrentDocumentAttachmentProjectionError::InvalidRequest);
    }
    let view = MarkerCapacityView {
        schema_version: PROJECTION_SCHEMA_VERSION,
        state,
        revision_number: revision.value(),
        references: references.iter().map(|reference| ReferenceCapacityView {
            asset_id: reference.asset_id().as_str(), label: reference.label(),
        }).collect(),
    };
    serde_json::to_writer(&mut MarkerByteBudget(MAX_CURRENT_ATTACHMENT_MARKER_BYTES), &view)
        .map_err(|_| CurrentDocumentAttachmentProjectionError::InvalidRequest)
}

/// Reads only a validated Ready marker for the exact current revision. The caller must
/// separately verify the complete association catalog under the shared workspace claim.
pub(crate) fn decode_ready_current_references(
    text: &str,
    revision: DocumentRevisionNumber,
) -> Result<
    Vec<AssetReference>,
    cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError,
> {
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError as Error;
    let marker: ProjectionMarker =
        serde_json::from_str(text).map_err(|_| Error::CorruptedSource)?;
    if marker.schema_version != PROJECTION_SCHEMA_VERSION {
        return Err(Error::UnsupportedSchema);
    }
    if marker.references.len() > MAX_DOCUMENT_ATTACHMENTS {
        return Err(Error::LimitExceeded);
    }
    validate_marker(&marker).map_err(|_| Error::CorruptedSource)?;
    if marker.state != MarkerState::Ready || marker.revision_number != revision.value() {
        return Err(Error::ProjectionNotReady);
    }
    marker_references(&marker).map_err(|_| Error::CorruptedSource)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum MarkerState {
    Applying,
    Ready,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectionMarker {
    schema_version: u32,
    state: MarkerState,
    revision_number: u64,
    references: Vec<ProjectionReference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectionReference {
    asset_id: String,
    label: String,
}

pub struct LocalCurrentDocumentAttachmentProjection {
    app_data_root: PathBuf,
    root: PathBuf,
    catalog: DurableAssetAssociationCatalog,
    #[cfg(test)]
    marker_publications: std::sync::atomic::AtomicUsize,
}

pub(crate) struct CurrentAttachmentProjectionSnapshot {
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    marker: Option<ProjectionMarker>,
    associations: Vec<AssetAssociation>,
}

impl CurrentAttachmentProjectionSnapshot {
    pub(crate) fn associations(&self) -> &[AssetAssociation] {
        &self.associations
    }
}

impl LocalCurrentDocumentAttachmentProjection {
    pub fn new(app_data_root: PathBuf) -> Self {
        Self {
            catalog: DurableAssetAssociationCatalog::new(app_data_root.clone()),
            root: app_data_root.join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT),
            app_data_root,
            #[cfg(test)]
            marker_publications: Default::default(),
        }
    }

    fn publish_marker(
        &self,
        path: &Path,
        marker: ProjectionMarker,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        self.publish_marker_with_completion(path, marker, |path, expected| self.finish_marker_publication(path, expected))
    }

    fn publish_marker_with_completion(
        &self,
        path: &Path,
        marker: ProjectionMarker,
        complete: impl FnOnce(&Path, &ProjectionMarker) -> Result<(), CurrentDocumentAttachmentProjectionError>,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        write_marker(path, marker.clone())?;
        complete(path, &marker)?;
        self.verify_marker_publication(path, &marker)?;
        #[cfg(test)]
        self.marker_publications.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    fn finish_marker_publication(&self, path: &Path, _expected: &ProjectionMarker) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        #[cfg(target_os = "macos")]
        {
            let mut files = Vec::new();
            let mut paths = Vec::new();
            self.complete_marker_directories_with(path, |directory| {
                files.push(fs::File::open(directory).map_err(|_| CurrentDocumentAttachmentProjectionError::StorageUnavailable)?);
                paths.push(directory.to_path_buf());
                Ok(())
            })?;
            crate::local_atomic_file::sync_publication_directory_chain(&files)
                .map_err(|_| CurrentDocumentAttachmentProjectionError::StorageUnavailable)?;
            for directory in paths { validate_directories(&self.app_data_root, &directory).map_err(map_marker_directory_error)?; }
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        { self.complete_marker_directories_with(path, |directory| {
            let file = fs::File::open(directory).map_err(|_| CurrentDocumentAttachmentProjectionError::StorageUnavailable)?;
            if !file.metadata().map_err(|_| CurrentDocumentAttachmentProjectionError::StorageUnavailable)?.is_dir() {
                return Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable);
            }
            file.sync_all().map_err(|_| CurrentDocumentAttachmentProjectionError::StorageUnavailable)
        }) }
    }

    fn complete_marker_directories_with(
        &self,
        path: &Path,
        mut sync: impl FnMut(&Path) -> Result<(), CurrentDocumentAttachmentProjectionError>,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        if self.app_data_root.as_os_str().is_empty() || path.strip_prefix(&self.app_data_root).is_err() {
            return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
        }
        let mut directory = path.parent().ok_or(CurrentDocumentAttachmentProjectionError::CorruptedProjection)?;
        loop {
            validate_directories(&self.app_data_root, directory).map_err(map_marker_directory_error)?;
            sync(directory)?;
            validate_directories(&self.app_data_root, directory).map_err(map_marker_directory_error)?;
            if directory == self.app_data_root { return Ok(()); }
            directory = directory.parent().ok_or(CurrentDocumentAttachmentProjectionError::CorruptedProjection)?;
        }
    }

    fn verify_marker_publication(&self, path: &Path, expected: &ProjectionMarker) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        let actual = read_marker(&self.app_data_root, path)?.ok_or(CurrentDocumentAttachmentProjectionError::StorageUnavailable)?;
        validate_marker(&actual)?;
        if &actual != expected { return Err(CurrentDocumentAttachmentProjectionError::Conflict); }
        Ok(())
    }

    /// Reads the current public association catalog for guarded restore compensation.
    pub(crate) fn current_associations(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Vec<AssetAssociation>, CurrentDocumentAttachmentProjectionError> {
        self.catalog
            .list_assets(workspace_id, document_id, MAX_DOCUMENT_ATTACHMENTS)
            .map_err(map_catalog_error)
    }

    /// Captures the current association and marker projection before a guarded restore attempt.
    pub(crate) fn snapshot_current(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<CurrentAttachmentProjectionSnapshot, CurrentDocumentAttachmentProjectionError> {
        let marker = read_marker(&self.app_data_root, &self.marker_path_for(workspace_id, document_id))?;
        if let Some(marker) = marker.as_ref() {
            validate_marker(marker)?;
        }
        Ok(CurrentAttachmentProjectionSnapshot {
            workspace_id: workspace_id.clone(),
            document_id: document_id.clone(),
            marker,
            associations: self.current_associations(workspace_id, document_id)?,
        })
    }

    /// Restores only a failed restore's derived association projection; the caller guards its current pointer.
    pub(crate) fn restore_snapshot_after_failed_revision(
        &mut self,
        snapshot: &CurrentAttachmentProjectionSnapshot,
        failed_revision: DocumentRevisionNumber,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        self.restore_snapshot_with_completion(snapshot, failed_revision, |projection, workspace| {
            projection.catalog.complete_unlink_recovery(workspace).map_err(map_catalog_error)
        })
    }

    fn restore_snapshot_with_completion(
        &mut self,
        snapshot: &CurrentAttachmentProjectionSnapshot,
        failed_revision: DocumentRevisionNumber,
        complete: impl FnOnce(&Self, &WorkspaceId) -> Result<(), CurrentDocumentAttachmentProjectionError>,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        let marker_path = self.marker_path_for(&snapshot.workspace_id, &snapshot.document_id);
        let current_marker = read_marker(&self.app_data_root, &marker_path)?;
        if let Some(marker) = current_marker.as_ref() {
            validate_marker(marker)?;
            if marker.revision_number > failed_revision.value() {
                return Err(CurrentDocumentAttachmentProjectionError::Conflict);
            }
        }
        let references = snapshot
            .associations
            .iter()
            .map(|association| {
                AssetReference::new(association.asset_id().clone(), association.label())
                    .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let previous_revision = snapshot
            .marker
            .as_ref()
            .map(|marker| marker.revision_number)
            .unwrap_or(1);
        let request = CurrentDocumentAttachmentProjectionRequest::new(
            snapshot.workspace_id.clone(),
            snapshot.document_id.clone(),
            DocumentRevisionNumber::new(previous_revision)
                .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)?,
            references,
        )
        .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)?;
        // Compensation republishes the captured marker, not a new Applying envelope.
        // Preserve readable legacy Ready markers at the exact byte limit.
        if request.references().len() > MAX_DOCUMENT_ATTACHMENTS
            || request.references().iter().any(|reference| {
                !current_association_record_fits(request.document_id(), reference.label())
            })
        {
            return Err(CurrentDocumentAttachmentProjectionError::InvalidRequest);
        }
        if let Some(marker) = snapshot.marker.as_ref() {
            serde_json::to_writer(&mut MarkerByteBudget(MAX_CURRENT_ATTACHMENT_MARKER_BYTES), marker)
                .map_err(|_| CurrentDocumentAttachmentProjectionError::InvalidRequest)?;
        }
        // A prior compensation may have removed a leaf before its directory barrier
        // failed. Finish recovery before further effects or restoring the old marker.
        complete(self, &snapshot.workspace_id)?;
        self.reconcile(&request)?;
        match snapshot.marker.clone() {
            Some(marker) => self.publish_marker(&marker_path, marker)?,
            None => match fs::remove_file(&marker_path) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(_) => return Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable),
            },
        }
        if !self.catalog_matches(&request)? {
            return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
        }
        Ok(())
    }

    /// Reconstructs a known previous association snapshot after a crashed restore.
    /// The caller must still guard and compare-and-set the exact failed current pointer.
    pub(crate) fn restore_known_version_after_failed_revision(
        &mut self,
        request: &CurrentDocumentAttachmentProjectionRequest,
        failed_revision: DocumentRevisionNumber,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        self.restore_known_version_with_completion(request, failed_revision, |projection, workspace| {
            projection.catalog.complete_unlink_recovery(workspace).map_err(map_catalog_error)
        })
    }

    fn restore_known_version_with_completion(
        &mut self,
        request: &CurrentDocumentAttachmentProjectionRequest,
        failed_revision: DocumentRevisionNumber,
        complete: impl FnOnce(&Self, &WorkspaceId) -> Result<(), CurrentDocumentAttachmentProjectionError>,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        validate_attachment_envelope(
            request.document_id(), request.revision_number(), request.references(), MarkerState::Ready,
        )?;
        let applying_fits = validate_current_attachment_storage(
            request.document_id(), request.revision_number(), request.references(),
        ).is_ok();
        let marker_path = self.marker_path(request);
        if let Some(marker) = read_marker(&self.app_data_root, &marker_path)? {
            validate_marker(&marker)?;
            if marker.revision_number > failed_revision.value() {
                return Err(CurrentDocumentAttachmentProjectionError::Conflict);
            }
        }
        complete(self, request.workspace_id())?;
        // The caller retains the failed current pointer and recovery journal until
        // catalog/Ready readback. A legacy Ready envelope may fit where Applying
        // does not; keep the prior marker until reconciliation instead of writing
        // an unreadable intermediate record. Partial failure remains retryable.
        if applying_fits {
            self.publish_marker(&marker_path, marker(request, MarkerState::Applying))?;
        }
        self.reconcile(request)?;
        self.publish_marker(&marker_path, marker(request, MarkerState::Ready))?;
        if !self.catalog_matches(request)? {
            return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
        }
        Ok(())
    }

    fn marker_path_for(&self, workspace_id: &WorkspaceId, document_id: &DocumentId) -> PathBuf {
        self.root
            .join(hex(workspace_id.as_str()))
            .join(hex(document_id.as_str()))
            .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE)
    }

    fn marker_path(&self, request: &CurrentDocumentAttachmentProjectionRequest) -> PathBuf {
        self.marker_path_for(request.workspace_id(), request.document_id())
    }

    fn catalog_matches(
        &self,
        request: &CurrentDocumentAttachmentProjectionRequest,
    ) -> Result<bool, CurrentDocumentAttachmentProjectionError> {
        let current = self
            .catalog
            .list_assets(
                request.workspace_id(),
                request.document_id(),
                MAX_DOCUMENT_ATTACHMENTS,
            )
            .map_err(map_catalog_error)?;
        Ok(associations_match_references(
            &current,
            request.references(),
        ))
    }

    fn reconcile(
        &mut self,
        request: &CurrentDocumentAttachmentProjectionRequest,
    ) -> Result<(), CurrentDocumentAttachmentProjectionError> {
        let current = self
            .catalog
            .list_assets(
                request.workspace_id(),
                request.document_id(),
                MAX_DOCUMENT_ATTACHMENTS,
            )
            .map_err(map_catalog_error)?;
        for association in current {
            let desired = request
                .references()
                .iter()
                .find(|reference| reference.asset_id() == association.asset_id());
            if desired.is_none_or(|reference| reference.label() != association.label()) {
                self.catalog
                    .unlink(
                        request.workspace_id(),
                        association.asset_id(),
                        request.document_id(),
                    )
                    .map_err(map_catalog_error)?;
            }
        }
        for reference in request.references() {
            let association = AssetAssociation::new(
                reference.asset_id().clone(),
                request.document_id().clone(),
                reference.label(),
            )
            .map_err(|_| CurrentDocumentAttachmentProjectionError::InvalidRequest)?;
            self.catalog
                .link(request.workspace_id(), association)
                .map_err(map_catalog_error)?;
        }
        Ok(())
    }
}

impl LocalCurrentDocumentAttachmentProjection {
    fn replace_with_recovery_completion(
        &mut self,
        request: CurrentDocumentAttachmentProjectionRequest,
        complete: impl FnOnce(&Self, &CurrentDocumentAttachmentProjectionRequest) -> Result<(), CurrentDocumentAttachmentProjectionError>,
    ) -> Result<CurrentDocumentAttachmentProjectionOutcome, CurrentDocumentAttachmentProjectionError>
    {
        self.replace_with_publication_completion(request, complete, |projection, path, expected| projection.finish_marker_publication(path, expected))
    }

    fn replace_with_publication_completion(
        &mut self,
        request: CurrentDocumentAttachmentProjectionRequest,
        complete: impl FnOnce(&Self, &CurrentDocumentAttachmentProjectionRequest) -> Result<(), CurrentDocumentAttachmentProjectionError>,
        marker_complete: impl Fn(&Self, &Path, &ProjectionMarker) -> Result<(), CurrentDocumentAttachmentProjectionError>,
    ) -> Result<CurrentDocumentAttachmentProjectionOutcome, CurrentDocumentAttachmentProjectionError>
    {
        if request.references().len() > MAX_DOCUMENT_ATTACHMENTS
            || request.references().iter().any(|reference| !current_association_record_fits(request.document_id(), reference.label()))
        {
            return Err(CurrentDocumentAttachmentProjectionError::InvalidRequest);
        }
        let marker_path = self.marker_path(&request);
        let existing = read_marker(&self.app_data_root, &marker_path)?;
        if let Some(marker) = existing.as_ref() {
            validate_marker(marker)?;
            if marker.revision_number > request.revision_number().value() {
                return Err(CurrentDocumentAttachmentProjectionError::Conflict);
            }
            if marker.revision_number == request.revision_number().value() {
                if marker_references(marker)? != request.references() {
                    return Err(CurrentDocumentAttachmentProjectionError::Conflict);
                }
                if marker.state == MarkerState::Ready && self.catalog_matches(&request)? {
                    marker_complete(self, &marker_path, marker)?;
                    self.verify_marker_publication(&marker_path, marker)?;
                    return Ok(CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent);
                }
            }
        }

        validate_current_attachment_storage(request.document_id(), request.revision_number(), request.references())?;
        if existing.as_ref().is_some_and(|marker| marker.state == MarkerState::Applying) {
            complete(self, &request)?;
        }
        // No association effect needs an Applying checkpoint when the leased
        // catalog is already the exact target. Ready still uses the same atomic
        // synced publication; real changes retain their two-phase protocol.
        if self.catalog_matches(&request)? {
            self.publish_marker_with_completion(&marker_path, marker(&request, MarkerState::Ready), |path, expected| marker_complete(self, path, expected))?;
            return Ok(CurrentDocumentAttachmentProjectionOutcome::Applied);
        }
        self.publish_marker_with_completion(&marker_path, marker(&request, MarkerState::Applying), |path, expected| marker_complete(self, path, expected))?;
        self.reconcile(&request)?;
        self.publish_marker_with_completion(&marker_path, marker(&request, MarkerState::Ready), |path, expected| marker_complete(self, path, expected))?;
        Ok(CurrentDocumentAttachmentProjectionOutcome::Applied)
    }
}

impl CurrentDocumentAttachmentProjectionWriter for LocalCurrentDocumentAttachmentProjection {
    fn replace_current_document_attachments(
        &mut self,
        request: CurrentDocumentAttachmentProjectionRequest,
    ) -> Result<CurrentDocumentAttachmentProjectionOutcome, CurrentDocumentAttachmentProjectionError> {
        self.replace_with_recovery_completion(request, |projection, request| {
            projection.catalog.complete_unlink_recovery(request.workspace_id()).map_err(map_catalog_error)
        })
    }
}

fn marker(
    request: &CurrentDocumentAttachmentProjectionRequest,
    state: MarkerState,
) -> ProjectionMarker {
    ProjectionMarker {
        schema_version: PROJECTION_SCHEMA_VERSION,
        state,
        revision_number: request.revision_number().value(),
        references: request
            .references()
            .iter()
            .map(|reference| ProjectionReference {
                asset_id: reference.asset_id().as_str().to_string(),
                label: reference.label().to_string(),
            })
            .collect(),
    }
}

fn map_marker_directory_error(
    error: cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError,
) -> CurrentDocumentAttachmentProjectionError {
    match error {
        cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => CurrentDocumentAttachmentProjectionError::StorageUnavailable,
        _ => CurrentDocumentAttachmentProjectionError::CorruptedProjection,
    }
}

fn read_marker(
    root: &Path,
    path: &Path,
) -> Result<Option<ProjectionMarker>, CurrentDocumentAttachmentProjectionError> {
    let parent = path.parent().ok_or(CurrentDocumentAttachmentProjectionError::CorruptedProjection)?;
    validate_directories(root, parent).map_err(|error| match error {
        cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => {
            CurrentDocumentAttachmentProjectionError::StorageUnavailable
        }
        _ => CurrentDocumentAttachmentProjectionError::CorruptedProjection,
    })?;
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => (),
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
        }
        Ok(_) => return Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable),
    }
    let content = crate::local_reference_snapshot_io::read_bounded_text(
        path,
        MAX_CURRENT_ATTACHMENT_MARKER_BYTES as u64,
        cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable,
    ).map_err(|error| match error {
        cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError::StorageUnavailable => {
            CurrentDocumentAttachmentProjectionError::StorageUnavailable
        }
        _ => CurrentDocumentAttachmentProjectionError::CorruptedProjection,
    })?;
    serde_json::from_str(&content)
        .map(Some)
        .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)
}

fn write_marker(
    path: &Path,
    marker: ProjectionMarker,
) -> Result<(), CurrentDocumentAttachmentProjectionError> {
    let content = serde_json::to_string(&marker)
        .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)?;
    write_text_atomically(path, content)
        .map(|_| ())
        .map_err(|_| CurrentDocumentAttachmentProjectionError::StorageUnavailable)
}

fn validate_marker(
    marker: &ProjectionMarker,
) -> Result<(), CurrentDocumentAttachmentProjectionError> {
    if marker.schema_version != PROJECTION_SCHEMA_VERSION || marker.revision_number == 0 {
        return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
    }
    let references = marker_references(marker)?;
    if references.len() > MAX_DOCUMENT_ATTACHMENTS {
        return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
    }
    Ok(())
}

fn marker_references(
    marker: &ProjectionMarker,
) -> Result<Vec<AssetReference>, CurrentDocumentAttachmentProjectionError> {
    let references = marker
        .references
        .iter()
        .map(|reference| {
            AssetReference::new(
                AssetId::from_sha256_hex(&reference.asset_id)
                    .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)?,
                &reference.label,
            )
            .map_err(|_| CurrentDocumentAttachmentProjectionError::CorruptedProjection)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if references
        .windows(2)
        .any(|pair| pair[0].asset_id().as_str() >= pair[1].asset_id().as_str())
    {
        return Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection);
    }
    Ok(references)
}

fn associations_match_references(
    associations: &[AssetAssociation],
    references: &[AssetReference],
) -> bool {
    associations.len() == references.len()
        && associations
            .iter()
            .zip(references)
            .all(|(association, reference)| {
                association.asset_id() == reference.asset_id()
                    && association.label() == reference.label()
            })
}

const fn map_catalog_error(
    error: AssetAssociationCatalogError,
) -> CurrentDocumentAttachmentProjectionError {
    match error {
        AssetAssociationCatalogError::InvalidLimit => {
            CurrentDocumentAttachmentProjectionError::InvalidRequest
        }
        AssetAssociationCatalogError::Conflict => {
            CurrentDocumentAttachmentProjectionError::Conflict
        }
        AssetAssociationCatalogError::StorageUnavailable => {
            CurrentDocumentAttachmentProjectionError::StorageUnavailable
        }
        AssetAssociationCatalogError::CorruptedRecord
        | AssetAssociationCatalogError::UnsupportedSchema => {
            CurrentDocumentAttachmentProjectionError::CorruptedProjection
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

#[cfg(test)]
mod capacity_tests {
    use super::*;

    fn request(labels: Vec<String>, revision: u64) -> CurrentDocumentAttachmentProjectionRequest {
        CurrentDocumentAttachmentProjectionRequest::new(
            WorkspaceId::new("workspace-1").unwrap(),
            DocumentId::new("doc-1").unwrap(),
            DocumentRevisionNumber::new(revision).unwrap(),
            labels.into_iter().enumerate().map(|(index, label)| {
                AssetReference::new(
                    AssetId::from_sha256_hex(&format!("{index:064x}")).unwrap(), &label,
                ).unwrap()
            }).collect(),
        ).unwrap()
    }

    #[test]
    fn marker_directory_completion_stops_at_owned_root_and_preserves_each_failure() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-marker-chain-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&root.0).unwrap();
        let desired = request(Vec::new(), 1);
        let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
        writer.replace_current_document_attachments(desired.clone()).unwrap();
        let path = writer.marker_path(&desired);
        let bytes = fs::read(&path).unwrap();
        let mut expected = Vec::new();
        let mut directory = path.parent().unwrap();
        loop {
            expected.push(directory.to_path_buf());
            if directory == root.0 { break; }
            directory = directory.parent().unwrap();
        }
        assert_eq!(expected.len(), 4);
        let mut visited = Vec::new();
        writer.complete_marker_directories_with(&path, |directory| {
            visited.push(directory.to_path_buf());
            fs::File::open(directory).unwrap().sync_all().unwrap();
            Ok(())
        }).unwrap();
        assert_eq!(visited, expected);
        for fail_at in 0..expected.len() {
            let mut visited = Vec::new();
            let result = writer.complete_marker_directories_with(&path, |directory| {
                visited.push(directory.to_path_buf());
                if visited.len() == fail_at + 1 { Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable) } else { Ok(()) }
            });
            assert_eq!(result, Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable));
            assert_eq!(visited, expected[..=fail_at]);
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        assert_eq!(writer.complete_marker_directories_with(&root.0.parent().unwrap().join("foreign"), |_| panic!("outside ownership")), Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection));
    }

    #[cfg(unix)]
    #[test]
    fn marker_directory_redirect_after_completion_is_not_certified() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-marker-redirect-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&root.0).unwrap();
        let desired = request(Vec::new(), 1);
        let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
        writer.replace_current_document_attachments(desired.clone()).unwrap();
        let path = writer.marker_path(&desired);
        let before = fs::read(&path).unwrap();
        let saved = root.0.join("saved-owned-directory");
        let result = writer.complete_marker_directories_with(&path, |directory| {
            fs::rename(directory, &saved).unwrap();
            std::os::unix::fs::symlink(&saved, directory).unwrap();
            Ok(())
        });
        assert_eq!(result, Err(CurrentDocumentAttachmentProjectionError::CorruptedProjection));
        assert_eq!(fs::read(saved.join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE)).unwrap(), before);
    }

    #[test]
    fn marker_guards_reject_before_completion_or_mutation() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-marker-guards-{}", uuid::Uuid::new_v4())));
        fs::create_dir(&root.0).unwrap();
        let current = request(Vec::new(), 2);
        let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
        writer.replace_current_document_attachments(current.clone()).unwrap();
        let path = writer.marker_path(&current);
        let before = fs::read(&path).unwrap();
        for (desired, expected) in [
            (request(Vec::new(), 1), CurrentDocumentAttachmentProjectionError::Conflict),
            (request(vec!["L".repeat(7500); 140], 3), CurrentDocumentAttachmentProjectionError::InvalidRequest),
        ] {
            assert_eq!(writer.replace_with_publication_completion(desired, |_, _| panic!("guard before recovery"), |_, _, _| panic!("guard before publication completion")), Err(expected));
            assert_eq!(fs::read(&path).unwrap(), before);
            assert!(writer.catalog_matches(&current).unwrap());
        }
    }

    #[test]
    fn marker_publication_completion_failure_is_not_applied_or_already_current() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let mut observed = Vec::new();
        for existing in [false, true] {
            let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-marker-completion-{existing}-{}", uuid::Uuid::new_v4())));
            fs::create_dir(&root.0).unwrap();
            let desired = request(Vec::new(), 1);
            let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
            if existing { writer.replace_current_document_attachments(desired.clone()).unwrap(); }
            let path = writer.marker_path(&desired);
            let expected = serde_json::to_vec(&marker(&desired, MarkerState::Ready)).unwrap();
            let called = std::cell::Cell::new(false);
            let result = writer.replace_with_publication_completion(desired.clone(), |_, _| Ok(()), |_, path, expected| {
                assert_eq!(read_marker(&root.0, path).unwrap().as_ref(), Some(expected));
                called.set(true);
                Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable)
            });
            observed.push((existing, result.err(), called.get(), fs::read(&path).unwrap() == expected));
            if result.is_err() {
                drop(writer);
                let mut retry = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
                assert_eq!(retry.replace_current_document_attachments(desired).unwrap(), CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent);
                assert_eq!(fs::read(&path).unwrap(), expected);
            }
        }
        let unavailable = Some(CurrentDocumentAttachmentProjectionError::StorageUnavailable);
        assert_eq!(observed, vec![(false, unavailable, true, true), (true, unavailable, true, true)]);
    }

    #[test]
    fn marker_publication_completion_drift_is_not_success_or_overwritten() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let mut observed = Vec::new();
        for existing in [false, true] {
            let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-marker-drift-{existing}-{}", uuid::Uuid::new_v4())));
            fs::create_dir(&root.0).unwrap();
            let desired = request(Vec::new(), 1);
            let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
            if existing { writer.replace_current_document_attachments(desired.clone()).unwrap(); }
            let path = writer.marker_path(&desired);
            let replacement = marker(&request(Vec::new(), 2), MarkerState::Ready);
            let bytes = serde_json::to_vec(&replacement).unwrap();
            let result = writer.replace_with_publication_completion(desired, |_, _| Ok(()), |_, path, _| {
                write_marker(path, replacement.clone()).unwrap();
                Ok(())
            });
            observed.push((existing, result.err(), fs::read(&path).unwrap() == bytes));
        }
        let conflict = Some(CurrentDocumentAttachmentProjectionError::Conflict);
        assert_eq!(observed, vec![(false, conflict, true), (true, conflict, true)]);
    }

    #[test]
    fn compensation_retry_completion_failure_preserves_partial_and_matched_catalog() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let mut observed = Vec::new();
        for known_version in [false, true] {
            for removed in [1, 2] {
                let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
                let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-compensation-completion-{known_version}-{removed}-{}-{nonce}", std::process::id())));
                fs::create_dir(&root.0).unwrap();
                let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
                let previous = request(Vec::new(), 1);
                writer.replace_current_document_attachments(previous.clone()).unwrap();
                let snapshot = writer.snapshot_current(previous.workspace_id(), previous.document_id()).unwrap();
                let failed = request(vec!["A".into(), "B".into()], 2);
                writer.replace_current_document_attachments(failed.clone()).unwrap();
                let path = writer.marker_path(&failed);
                for reference in failed.references().iter().take(removed) {
                    let leaf = root.0.join("assets/associations").join(hex(failed.workspace_id().as_str()))
                        .join("by-asset").join(reference.asset_id().as_str())
                        .join(format!("{}.link", hex(failed.document_id().as_str())));
                    fs::remove_file(leaf).unwrap();
                }
                let before = fs::read(&path).unwrap();
                drop(writer);
                let mut restarted = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
                let called = std::cell::Cell::new(false);
                let complete = |_: &LocalCurrentDocumentAttachmentProjection, _: &WorkspaceId| {
                    called.set(true);
                    Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable)
                };
                let revision = DocumentRevisionNumber::new(2).unwrap();
                let result = if known_version {
                    restarted.restore_known_version_with_completion(&previous, revision, complete)
                } else {
                    restarted.restore_snapshot_with_completion(&snapshot, revision, complete)
                };
                let remaining = restarted.catalog.list_assets(previous.workspace_id(), previous.document_id(), 10).unwrap().len();
                observed.push((known_version, removed, result.err(), called.get(), fs::read(&path).unwrap() == before, remaining));
                if result.is_err() {
                    drop(restarted);
                    let mut retry = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
                    if known_version {
                        retry.restore_known_version_after_failed_revision(&previous, revision).unwrap();
                    } else {
                        retry.restore_snapshot_after_failed_revision(&snapshot, revision).unwrap();
                    }
                    assert!(retry.catalog_matches(&previous).unwrap());
                    assert_eq!(fs::read(&path).unwrap(), serde_json::to_vec(&marker(&previous, MarkerState::Ready)).unwrap());
                    drop(retry);
                    let mut replay = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
                    assert_eq!(replay.replace_current_document_attachments(previous).unwrap(), CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent);
                }
            }
        }
        let unavailable = Some(CurrentDocumentAttachmentProjectionError::StorageUnavailable);
        assert_eq!(observed, vec![
            (false, 1, unavailable, true, true, 1), (false, 2, unavailable, true, true, 0),
            (true, 1, unavailable, true, true, 1), (true, 2, unavailable, true, true, 0),
        ]);
    }

    #[test]
    fn applying_recovery_completion_failure_preserves_checkpoint_for_matched_and_partial_catalog() {
        struct OwnedRoot(PathBuf);
        impl Drop for OwnedRoot { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let mut observed = Vec::new();
        for removed in [1, 2] {
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let root = OwnedRoot(std::env::temp_dir().join(format!("cabinet-applying-completion-{removed}-{}-{nonce}", std::process::id())));
            fs::create_dir(&root.0).unwrap();
            let mut writer = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
            let previous = request(vec!["A".into(), "B".into()], 1);
            writer.replace_current_document_attachments(previous.clone()).unwrap();
            let desired = request(Vec::new(), 2);
            let path = writer.marker_path(&desired);
            write_marker(&path, marker(&desired, MarkerState::Applying)).unwrap();
            for reference in previous.references().iter().take(removed) {
                let leaf = root.0.join("assets/associations").join(hex(previous.workspace_id().as_str()))
                    .join("by-asset").join(reference.asset_id().as_str())
                    .join(format!("{}.link", hex(previous.document_id().as_str())));
                fs::remove_file(leaf).unwrap();
            }
            let before = fs::read(&path).unwrap();
            drop(writer);
            let mut restarted = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
            let called = std::cell::Cell::new(false);
            let result = restarted.replace_with_recovery_completion(desired.clone(), |_, _| {
                called.set(true);
                Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable)
            });
            let remaining = restarted.catalog.list_assets(desired.workspace_id(), desired.document_id(), 10).unwrap().len();
            observed.push((removed, result.err(), called.get(), fs::read(&path).unwrap() == before, remaining));
            if result.is_err() {
                drop(restarted);
                let mut retry = LocalCurrentDocumentAttachmentProjection::new(root.0.clone());
                assert_eq!(retry.replace_current_document_attachments(desired.clone()).unwrap(), CurrentDocumentAttachmentProjectionOutcome::Applied);
                assert!(retry.catalog_matches(&desired).unwrap());
                assert_eq!(read_marker(&root.0, &path).unwrap().unwrap().state, MarkerState::Ready);
                assert_eq!(retry.replace_current_document_attachments(desired).unwrap(), CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent);
            }
        }
        let unavailable = Some(CurrentDocumentAttachmentProjectionError::StorageUnavailable);
        assert_eq!(observed, vec![(1, unavailable, true, true, 1), (2, unavailable, true, true, 0)]);
    }

    #[test]
    fn matched_catalog_publishes_only_ready_and_replays_without_another_publication() {
        for labels in [Vec::new(), vec!["A".to_string()]] {
            let desired = request(labels, 1);
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("cabinet-matched-marker-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let mut projection = LocalCurrentDocumentAttachmentProjection::new(root.clone());
            for reference in desired.references() {
                projection.catalog.link(desired.workspace_id(), AssetAssociation::new(
                    reference.asset_id().clone(), desired.document_id().clone(), reference.label(),
                ).unwrap()).unwrap();
            }
            assert_eq!(projection.replace_current_document_attachments(desired.clone()).unwrap(),
                CurrentDocumentAttachmentProjectionOutcome::Applied);
            let publications = projection.marker_publications.load(std::sync::atomic::Ordering::Relaxed);
            let expected = serde_json::to_vec(&marker(&desired, MarkerState::Ready)).unwrap();
            assert_eq!(fs::read(projection.marker_path(&desired)).unwrap(), expected);
            let mut restarted = LocalCurrentDocumentAttachmentProjection::new(root.clone());
            assert_eq!(restarted.replace_current_document_attachments(desired.clone()).unwrap(),
                CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent);
            assert_eq!(restarted.marker_publications.load(std::sync::atomic::Ordering::Relaxed), 0);
            assert!(restarted.catalog_matches(&desired).unwrap());
            fs::remove_dir_all(&root).unwrap();
            assert_eq!(publications, 1, "no association mutation requires no intermediate Applying publication");
        }
    }

    #[test]
    fn changed_catalog_keeps_applying_and_ready_publications() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("cabinet-changed-marker-{}-{nonce}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut projection = LocalCurrentDocumentAttachmentProjection::new(root.clone());
        projection.replace_current_document_attachments(request(vec!["A".into()], 1)).unwrap();
        projection.marker_publications.store(0, std::sync::atomic::Ordering::Relaxed);
        let changed = request(vec!["B".into()], 2);
        projection.replace_current_document_attachments(changed.clone()).unwrap();
        let publications = projection.marker_publications.load(std::sync::atomic::Ordering::Relaxed);
        assert!(projection.catalog_matches(&changed).unwrap());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(publications, 2, "real association changes still require Applying and Ready");
    }

    #[test]
    fn borrowed_capacity_codec_matches_owned_marker_with_unicode_and_escapes() {
        let request = request(vec!["한글 \"quote\" \\path\n\tcontrol".into()], u64::MAX);
        for state in [MarkerState::Applying, MarkerState::Ready] {
            let owned = serde_json::to_vec(&marker(&request, state)).unwrap();
            let borrowed = MarkerCapacityView {
                schema_version: PROJECTION_SCHEMA_VERSION,
                state,
                revision_number: request.revision_number().value(),
                references: request.references().iter().map(|reference| ReferenceCapacityView {
                    asset_id: reference.asset_id().as_str(), label: reference.label(),
                }).collect(),
            };
            assert_eq!(serde_json::to_vec(&borrowed).unwrap(), owned);
            let mut exact = MarkerByteBudget(owned.len());
            serde_json::to_writer(&mut exact, &borrowed).unwrap();
            assert_eq!(exact.0, 0);
            assert!(serde_json::to_writer(&mut MarkerByteBudget(owned.len() - 1), &borrowed).is_err());
            let mut extra = MarkerByteBudget(owned.len() + 1);
            serde_json::to_writer(&mut extra, &borrowed).unwrap();
            assert_eq!(extra.0, 1);
        }
    }

    #[test]
    fn aggregate_applying_envelope_checks_exact_existing_one_mib_limit() {
        let mut labels = vec!["L".repeat(7500); 138];
        let base = request(labels.clone(), 1);
        let base_bytes = serde_json::to_vec(&marker(&base, MarkerState::Applying)).unwrap().len();
        assert!(base_bytes < MAX_CURRENT_ATTACHMENT_MARKER_BYTES);
        let mut remaining = MAX_CURRENT_ATTACHMENT_MARKER_BYTES - base_bytes;
        for label in &mut labels {
            let extra = remaining.min(500);
            label.push_str(&"L".repeat(extra));
            remaining -= extra;
        }
        assert_eq!(remaining, 0);
        let exact = request(labels.clone(), 1);
        assert_eq!(serde_json::to_vec(&marker(&exact, MarkerState::Applying)).unwrap().len(), MAX_CURRENT_ATTACHMENT_MARKER_BYTES);
        assert!(exact.references().iter().all(|reference| current_association_record_fits(exact.document_id(), reference.label())));
        assert!(validate_current_attachment_storage(exact.document_id(), exact.revision_number(), exact.references()).is_ok());
        labels.last_mut().unwrap().push('L');
        let over = request(labels, 1);
        assert_eq!(validate_current_attachment_storage(over.document_id(), over.revision_number(), over.references()), Err(CurrentDocumentAttachmentProjectionError::InvalidRequest));
    }

    #[test]
    fn snapshot_compensation_preserves_an_existing_exact_budget_ready_marker() {
        let mut labels = vec!["L".repeat(7500); 138];
        let base = request(labels.clone(), 1);
        let mut remaining = MAX_CURRENT_ATTACHMENT_MARKER_BYTES
            - serde_json::to_vec(&marker(&base, MarkerState::Ready)).unwrap().len();
        for label in &mut labels {
            let extra = remaining.min(500);
            label.push_str(&"L".repeat(extra));
            remaining -= extra;
        }
        assert_eq!(remaining, 0);
        let previous = request(labels, 1);
        let bytes = serde_json::to_vec(&marker(&previous, MarkerState::Ready)).unwrap();
        assert_eq!(bytes.len(), MAX_CURRENT_ATTACHMENT_MARKER_BYTES);
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("cabinet-marker-compensation-{}-{nonce}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut projection = LocalCurrentDocumentAttachmentProjection::new(root.clone());
        for reference in previous.references() {
            projection.catalog.link(previous.workspace_id(), AssetAssociation::new(
                reference.asset_id().clone(), previous.document_id().clone(), reference.label(),
            ).unwrap()).unwrap();
        }
        let path = projection.marker_path(&previous);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &bytes).unwrap();
        let snapshot = projection.snapshot_current(previous.workspace_id(), previous.document_id()).unwrap();
        projection.replace_current_document_attachments(request(Vec::new(), 2)).unwrap();
        let restored = projection.restore_snapshot_after_failed_revision(&snapshot, DocumentRevisionNumber::new(2).unwrap());
        if restored.is_ok() {
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert!(projection.catalog_matches(&previous).unwrap());
        }
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(restored, Ok(()), "Ready-only compensation must not require a larger Applying envelope");
    }

    #[test]
    fn known_version_compensation_recovers_exact_ready_budget_and_rejects_oversize_without_writes() {
        for excess in [0, 1] {
            let mut labels = vec!["L".repeat(7500); 138];
            let base = request(labels.clone(), 1);
            let mut remaining = MAX_CURRENT_ATTACHMENT_MARKER_BYTES + excess
                - serde_json::to_vec(&marker(&base, MarkerState::Ready)).unwrap().len();
            for label in &mut labels {
                let extra = remaining.min(500);
                label.push_str(&"L".repeat(extra));
                remaining -= extra;
            }
            assert_eq!(remaining, 0);
            let previous = request(labels, 1);
            let ready_bytes = serde_json::to_vec(&marker(&previous, MarkerState::Ready)).unwrap();
            assert_eq!(ready_bytes.len(), MAX_CURRENT_ATTACHMENT_MARKER_BYTES + excess);
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("cabinet-marker-known-compensation-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let mut projection = LocalCurrentDocumentAttachmentProjection::new(root.clone());
            let failed = request(Vec::new(), 2);
            projection.replace_current_document_attachments(failed.clone()).unwrap();
            let path = projection.marker_path(&failed);
            let before = fs::read(&path).unwrap();
            if excess == 0 {
                let blocked = root.join("assets/associations")
                    .join(hex(previous.workspace_id().as_str())).join("by-asset")
                    .join(previous.references()[1].asset_id().as_str());
                fs::create_dir_all(blocked.parent().unwrap()).unwrap();
                projection.catalog.block_link_publication_for_test(previous.references()[1].asset_id().clone());
                assert_eq!(
                    projection.restore_known_version_after_failed_revision(
                        &previous, DocumentRevisionNumber::new(2).unwrap(),
                    ),
                    Err(CurrentDocumentAttachmentProjectionError::StorageUnavailable),
                );
                assert_eq!(fs::read(&path).unwrap(), before, "partial fallback must not publish Ready");
                fs::remove_file(&blocked).unwrap();
                let partial = projection.current_associations(previous.workspace_id(), previous.document_id()).unwrap();
                assert_eq!(partial.len(), 1, "first link was published before injected second-link failure");
                projection = LocalCurrentDocumentAttachmentProjection::new(root.clone());
            }
            let restored = projection.restore_known_version_after_failed_revision(
                &previous, DocumentRevisionNumber::new(2).unwrap(),
            );
            if excess == 1 {
                assert_eq!(fs::read(&path).unwrap(), before);
                assert!(projection.catalog_matches(&failed).unwrap());
            } else if restored.is_ok() {
                assert_eq!(fs::read(&path).unwrap(), ready_bytes);
                assert!(projection.catalog_matches(&previous).unwrap());
                let mut restarted = LocalCurrentDocumentAttachmentProjection::new(root.clone());
                restarted.restore_known_version_after_failed_revision(
                    &previous, DocumentRevisionNumber::new(2).unwrap(),
                ).unwrap();
                assert_eq!(fs::read(&path).unwrap(), ready_bytes);
                assert!(restarted.catalog_matches(&previous).unwrap());
            }
            fs::remove_dir_all(&root).unwrap();
            let expected = if excess == 0 { Ok(()) } else { Err(CurrentDocumentAttachmentProjectionError::InvalidRequest) };
            assert_eq!(restored, expected, "existing readable Ready compensation and oversized no-write");
        }
    }
}
