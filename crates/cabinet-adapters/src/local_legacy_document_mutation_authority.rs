//! Legacy commands share asset-reservation authority and a canonical compatibility transaction bridge.
//! The bridge preserves client version identities, appends normalized Known snapshots from
//! complete physical evidence and never rewrites historical Unknown records or migrates stores.
//! Normal and whole-store-borrowed local ports require exact issuing identity plus
//! a sealed local namespace; neither scope proof certifies a complete store snapshot.

use std::path::PathBuf;

use cabinet_domain::asset::{AssetId, AssetReference};
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath};
use cabinet_domain::document_revision::{
    DocumentExpectedCurrentVersion, DocumentMutationFingerprint, DocumentMutationKind,
    DocumentOperationId, DocumentOperationIdentity,
};
use cabinet_domain::version::{
    AttachmentSnapshotState, DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId,
    VersionSummary,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_availability::{AssetAvailability, AssetAvailabilityBatchResolver};
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalState, DocumentRevisionCommitError,
    DocumentRevisionCommitPort, DocumentRevisionCommitRequest, DocumentRevisionCommitResult,
    DocumentRevisionRecoveryPort,
};
use cabinet_ports::document_revision_metadata::{
    DocumentRevisionClock, DocumentRevisionNumberAllocator,
};
use cabinet_ports::version_preparation::VersionPreparationPort;
use cabinet_ports::version_store::{
    HistoryPageRequest, VersionRecord, VersionSnapshot, VersionStore,
};
use cabinet_usecases::document_revision_commit::{
    CommitDocumentRevisionError, CommitDocumentRevisionUsecase,
};
use cabinet_usecases::document_revision_recovery::RecoverDocumentRevisionOperationUsecase;
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::WorkspaceAssetMutationGuard;
use sha2::{Digest, Sha256};

use crate::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use crate::durable_asset_original_deletion_operation_repository::NoActiveAssetDeletionSnapshot;
use crate::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use crate::local_asset_availability_resolver::LocalAssetAvailabilityResolver;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_attachment_projection::{
    LocalCurrentDocumentAttachmentProjection, MAX_DOCUMENT_ATTACHMENTS,
};
use crate::local_current_document_revision_projection::{
    LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT, LocalCurrentDocumentRevisionProjectionWriter,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_asset_mutation_scope::{
    authorize_document_asset_scope, authorize_document_asset_scope_with_reservations,
    verify_ready_document_assets,
};
use crate::local_document_mutation_lock::{LocalDocumentMutationGuard, LocalDocumentMutationLock};
use crate::local_document_operation_journal::LocalDocumentOperationJournal;
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_document_revision_metadata::{
    LocalDocumentRevisionMetadataSource, LocalDocumentRevisionNumberAllocator,
};
use crate::local_version_store::LocalVersionStore;
use crate::local_workspace_mutation_claim::{
    LocalWorkspaceMutationClaim, LocalWorkspaceMutationOrigin,
};

const LEGACY_VERSION_ROOT: &str = "authoring-versions";
const LEGACY_POINTER_ROOT: &str = "authoring-current-version";

// Only used after an identical Claimed operation has no prepared record and fresh
// expected/current/history/body/path guards have passed. Existing preparations are
// always recovered by the common commit adapter, never reconstructed here.
struct LegacyUnpreparedRevisionRecovery<'a> {
    versions: &'a mut LocalVersionStore,
    pointer: &'a mut LocalCurrentDocumentVersionPointer,
    request: DocumentRevisionCommitRequest,
}

impl DocumentRevisionRecoveryPort for LegacyUnpreparedRevisionRecovery<'_> {
    fn recover_revision(
        &mut self,
        identity: DocumentOperationIdentity,
    ) -> Result<DocumentRevisionCommitResult, DocumentRevisionCommitError> {
        if &identity != self.request.identity() {
            return Err(DocumentRevisionCommitError::IdentityMismatch);
        }
        GuardedDocumentRevisionCommit::new(self.versions, self.pointer)
            .commit_revision(self.request.clone())
    }
}

/// Scope authorization/readback and canonical compatibility bridge with immutable bootstrap policy.
pub struct LocalLegacyDocumentMutationAuthority {
    root: PathBuf,
    body_policy: DocumentBodyPolicy,
}

/// No raw paths or metadata escape authorization failures; unavailable evidence
/// remains recovery-required and expected-version conflicts precede effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyDocumentMutationAuthorityError {
    InvalidInput,
    InvalidAuthority,
    Conflict,
    RecoveryRequired,
}

/// Compatibility input preserves client version/snapshot identity and document path.
/// No Debug implementation exposes the source body or user metadata.
pub struct CanonicalLegacyRevisionInput {
    path: String,
    body: String,
    expected: Option<String>,
    version: String,
    snapshot: String,
    author: String,
    summary: String,
}

impl CanonicalLegacyRevisionInput {
    /// None expected means creation; updates require the exact canonical current version.
    pub fn new(
        path: &str,
        body: &str,
        expected: Option<&str>,
        version: &str,
        snapshot: &str,
        author: &str,
        summary: &str,
    ) -> Self {
        Self {
            path: path.into(),
            body: body.into(),
            expected: expected.map(str::to_owned),
            version: version.into(),
            snapshot: snapshot.into(),
            author: author.into(),
            summary: summary.into(),
        }
    }
}

/// Keeps the exact caller's Root→Doc leases borrowed across command effects/handoff
/// and durable outcome readback. Acquiring this proof alone is not a zero-ref certificate;
/// canonical publication separately verifies the new version and Ready attachment projection.
pub struct AuthorizedLegacyDocumentMutation<'a, 'claim> {
    authority: &'a LocalLegacyDocumentMutationAuthority,
    workspace: WorkspaceId,
    document: DocumentId,
    _document_guard: &'a LocalDocumentMutationGuard,
    _root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
    _reservation_snapshot: Option<&'a NoActiveAssetDeletionSnapshot>,
}

impl LocalLegacyDocumentMutationAuthority {
    /// Construction performs no I/O and never reads runtime environment/configuration.
    pub fn new(root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        Self { root, body_policy }
    }

    /// Maintenance admission requires a validated same-root complete journal snapshot
    /// in addition to exact local Root→Doc provenance. The snapshot is not zero-ref proof.
    #[allow(clippy::too_many_arguments)]
    pub fn authorize_maintenance<'a, 'claim>(
        &'a self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected: Option<&VersionId>,
        document_guard: &'a LocalDocumentMutationGuard,
        root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &impl LocalWorkspaceMutationOrigin,
        snapshot: &'a NoActiveAssetDeletionSnapshot,
    ) -> Result<AuthorizedLegacyDocumentMutation<'a, 'claim>, LegacyDocumentMutationAuthorityError>
    {
        if !snapshot.matches(&LocalWorkspaceMutationClaim::new(self.root.clone())) {
            return Err(LegacyDocumentMutationAuthorityError::InvalidAuthority);
        }
        self.authorize_current(
            workspace,
            document,
            expected,
            None,
            document_guard,
            root_guard,
            origin,
            Some(snapshot),
        )
    }

    /// Requires exact issuing normal/borrowed sealed local origin, local namespace
    /// and document identity before any reads. A same-root different port is not its issuer.
    /// Update/rename supply their expected current version; creation supplies None.
    /// A different canonical current version also conflicts before legacy effects, so a
    /// still-matching private pointer cannot authorize rollback of a newer canonical save.
    /// Canonical current is primary; private legacy pointers/history cease to be current
    /// authority once canonical current exists. Includes complete physical/canonical refs
    /// plus known legacy-current snapshot refs only for a pre-migration current.
    /// A legacy pointer without its snapshot fails closed; Unknown preserves physical refs.
    /// Legacy snapshot admission rejects redirected/non-file sources and bounds metadata
    /// at 1MiB and body by the immutable policy before reading; it never promotes Unknown.
    /// All referenced originals must be available before command effects; missing bytes or
    /// redirected object directories remain recovery-required, without writing a version.
    pub fn authorize<'a, 'claim>(
        &'a self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected_legacy: Option<&VersionId>,
        document_guard: &'a LocalDocumentMutationGuard,
        root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &impl LocalWorkspaceMutationOrigin,
    ) -> Result<AuthorizedLegacyDocumentMutation<'a, 'claim>, LegacyDocumentMutationAuthorityError>
    {
        self.authorize_current(
            workspace,
            document,
            expected_legacy,
            None,
            document_guard,
            root_guard,
            origin,
            None,
        )
    }

    /// A candidate-current retry may obtain a scope proof, but publication still requires
    /// an identical durable operation fingerprint. This never authorizes an arbitrary replay.
    #[allow(clippy::too_many_arguments)]
    pub fn authorize_revision<'a, 'claim>(
        &'a self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected: Option<&VersionId>,
        candidate: &VersionId,
        document_guard: &'a LocalDocumentMutationGuard,
        root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &impl LocalWorkspaceMutationOrigin,
    ) -> Result<AuthorizedLegacyDocumentMutation<'a, 'claim>, LegacyDocumentMutationAuthorityError>
    {
        self.authorize_current(
            workspace,
            document,
            expected,
            Some(candidate),
            document_guard,
            root_guard,
            origin,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn authorize_current<'a, 'claim>(
        &'a self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        expected_legacy: Option<&VersionId>,
        candidate: Option<&VersionId>,
        document_guard: &'a LocalDocumentMutationGuard,
        root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &impl LocalWorkspaceMutationOrigin,
        reservation_snapshot: Option<&'a NoActiveAssetDeletionSnapshot>,
    ) -> Result<AuthorizedLegacyDocumentMutation<'a, 'claim>, LegacyDocumentMutationAuthorityError>
    {
        use LegacyDocumentMutationAuthorityError as Error;
        if self.root.as_os_str().is_empty()
            || root_guard.workspace_id() != workspace
            || !root_guard.was_acquired_from(origin)
            || !origin
                .shares_local_authority_with(&LocalWorkspaceMutationClaim::new(self.root.clone()))
            || !document_guard.matches(
                &LocalDocumentMutationLock::new(self.root.clone()),
                workspace,
                document,
            )
        {
            return Err(Error::InvalidAuthority);
        }
        let canonical =
            LocalCurrentDocumentVersionPointer::new(self.root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(workspace, document)
                .map_err(|_| Error::RecoveryRequired)?;
        let legacy_current = if canonical.is_none() {
            LocalCurrentDocumentVersionPointer::new(self.root.join(LEGACY_POINTER_ROOT))
                .load_current_version(workspace, document)
                .map_err(|_| Error::RecoveryRequired)?
        } else {
            None
        };
        let current = canonical.as_ref().or(legacy_current.as_ref());
        if expected_legacy.is_some_and(|expected| {
            current != Some(expected)
                && candidate.is_none_or(|candidate| current != Some(candidate))
        }) {
            return Err(Error::Conflict);
        }
        let targets = match legacy_current {
            Some(version) => {
                let snapshot = LocalVersionStore::with_body_policy(
                    self.root.join(LEGACY_VERSION_ROOT),
                    self.body_policy,
                )
                .get_guarded_version_snapshot(workspace, document, &version)
                .map_err(|_| Error::RecoveryRequired)?
                .ok_or(Error::RecoveryRequired)?;
                if snapshot.document_id() != document {
                    return Err(Error::RecoveryRequired);
                }
                snapshot
                    .attachment_state()
                    .references()
                    .map(|refs| {
                        refs.iter()
                            .map(|reference| reference.asset_id().clone())
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            }
            None => Vec::new(),
        };
        match reservation_snapshot {
            Some(snapshot) => authorize_document_asset_scope_with_reservations(
                &self.root, workspace, document, root_guard, &targets, snapshot,
            ),
            None => authorize_document_asset_scope(
                &self.root, workspace, document, root_guard, &targets,
            ),
        }
        .map_err(|_| Error::RecoveryRequired)?;
        self.ensure_required_originals(workspace, document, &targets)?;
        Ok(AuthorizedLegacyDocumentMutation {
            authority: self,
            workspace: workspace.clone(),
            document: document.clone(),
            _document_guard: document_guard,
            _root_guard: root_guard,
            _reservation_snapshot: reservation_snapshot,
        })
    }

    fn ensure_required_originals(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
        legacy: &[AssetId],
    ) -> Result<(), LegacyDocumentMutationAuthorityError> {
        use LegacyDocumentMutationAuthorityError::RecoveryRequired;
        let mut assets = DurableAssetAssociationCatalog::new(self.root.clone())
            .list_workspace_associations_complete(workspace, 50_000)
            .map_err(|_| RecoveryRequired)?
            .into_iter()
            .filter(|item| item.document_id() == document)
            .map(|item| item.asset_id().clone())
            .collect::<Vec<_>>();
        if assets.len() > MAX_DOCUMENT_ATTACHMENTS {
            return Err(RecoveryRequired);
        }
        assets.extend_from_slice(legacy);
        let canonical =
            LocalCurrentDocumentVersionPointer::new(self.root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(workspace, document)
                .map_err(|_| RecoveryRequired)?;
        if let Some(version) = canonical {
            let snapshot = LocalVersionStore::with_body_policy(
                self.root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                self.body_policy,
            )
            .get_guarded_version_snapshot(workspace, document, &version)
            .map_err(|_| RecoveryRequired)?
            .ok_or(RecoveryRequired)?;
            if let Some(references) = snapshot.attachment_state().references() {
                if references.len() > MAX_DOCUMENT_ATTACHMENTS {
                    return Err(RecoveryRequired);
                }
                assets.extend(references.iter().map(|item| item.asset_id().clone()));
            }
        }
        assets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        assets.dedup();
        let workspace_segment = workspace
            .as_str()
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        for asset in &assets {
            let directory = self
                .root
                .join("assets/objects")
                .join(&workspace_segment)
                .join(&asset.as_str()[..2]);
            crate::local_reference_snapshot_io::validate_directories(&self.root, &directory)
                .map_err(|_| RecoveryRequired)?;
        }
        let availability = LocalAssetAvailabilityResolver::new(self.root.clone())
            .resolve_batch(workspace, &assets)
            .map_err(|_| RecoveryRequired)?;
        if availability.len() != assets.len()
            || availability
                .iter()
                .any(|item| item.availability() != AssetAvailability::Available)
        {
            return Err(RecoveryRequired);
        }
        Ok(())
    }
}

impl AuthorizedLegacyDocumentMutation<'_, '_> {
    /// Publishes only to the canonical transaction path while both borrowed leases live.
    /// Complete physical refs normalize Unknown in the NEW snapshot, never in old history.
    /// The stable client-version operation uses the common prepare/CAS/journal protocol;
    /// success requires matching current, Ready refs and durable body/version readback.
    /// Legacy-only updates require prior protected migration, not an ad-hoc history copy.
    /// A fresh creation cannot reuse an identity with retained canonical history;
    /// rejection precedes journal, pointer and version writes.
    pub fn publish_revision(
        &self,
        input: CanonicalLegacyRevisionInput,
    ) -> Result<VersionId, LegacyDocumentMutationAuthorityError> {
        use LegacyDocumentMutationAuthorityError as Error;
        let root = &self.authority.root;
        let policy = self.authority.body_policy;
        let workspace = &self.workspace;
        let document = &self.document;
        let path = DocumentPath::new(&input.path).map_err(|_| Error::InvalidInput)?;
        let body = DocumentBody::new(&input.body, policy).map_err(|_| Error::InvalidInput)?;
        let version = VersionId::new(&input.version).map_err(|_| Error::InvalidInput)?;
        let snapshot_ref =
            DocumentSnapshotRef::new(&input.snapshot).map_err(|_| Error::InvalidInput)?;
        let author = VersionAuthor::new(&input.author).map_err(|_| Error::InvalidInput)?;
        let summary = VersionSummary::new(&input.summary).map_err(|_| Error::InvalidInput)?;
        let expected = input
            .expected
            .as_deref()
            .map(VersionId::new)
            .transpose()
            .map_err(|_| Error::InvalidInput)?;
        let expected_guard = expected
            .clone()
            .map(DocumentExpectedCurrentVersion::MustMatch)
            .unwrap_or(DocumentExpectedCurrentVersion::MustNotExist);
        let mut versions =
            LocalVersionStore::with_body_policy(root.join(LOCAL_DOCUMENT_VERSION_ROOT), policy);
        let mut pointer =
            LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT));
        let physical = DurableAssetAssociationCatalog::new(root.clone())
            .list_workspace_associations_complete(workspace, 50_000)
            .map_err(|_| Error::RecoveryRequired)?
            .into_iter()
            .filter(|item| item.document_id() == document)
            .map(|item| AssetReference::new(item.asset_id().clone(), item.label()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Error::RecoveryRequired)?;
        if physical.len() > MAX_DOCUMENT_ATTACHMENTS {
            return Err(Error::RecoveryRequired);
        }
        let attachments =
            AttachmentSnapshotState::known(physical).map_err(|_| Error::RecoveryRequired)?;
        let current = pointer
            .load_current_version(workspace, document)
            .map_err(|_| Error::RecoveryRequired)?;
        if let Some(current) = current.as_ref() {
            let old = versions
                .get_guarded_version_snapshot(workspace, document, current)
                .map_err(|_| Error::RecoveryRequired)?
                .ok_or(Error::RecoveryRequired)?;
            if let Some(known) = old.attachment_state().references() {
                if Some(known) != attachments.references() {
                    return Err(Error::RecoveryRequired);
                }
            }
        }
        let encoded = serde_json::to_vec(&(
            workspace.as_str(),
            document.as_str(),
            &input.path,
            &input.body,
            &input.expected,
            &input.version,
            &input.snapshot,
            &input.author,
            &input.summary,
            attachments
                .references()
                .ok_or(Error::RecoveryRequired)?
                .iter()
                .map(|reference| (reference.asset_id().as_str(), reference.label()))
                .collect::<Vec<_>>(),
        ))
        .map_err(|_| Error::InvalidInput)?;
        let fingerprint =
            DocumentMutationFingerprint::new(&format!("sha256:{:x}", Sha256::digest(encoded)))
                .map_err(|_| Error::InvalidInput)?;
        let operation_key =
            serde_json::to_vec(&(workspace.as_str(), document.as_str(), version.as_str()))
                .map_err(|_| Error::InvalidInput)?;
        let operation =
            DocumentOperationId::new(&format!("legacy:{:x}", Sha256::digest(operation_key)))
                .map_err(|_| Error::InvalidInput)?;
        let identity = DocumentOperationIdentity::new(
            operation.clone(),
            workspace.clone(),
            document.clone(),
            if expected.is_some() {
                DocumentMutationKind::Update
            } else {
                DocumentMutationKind::Create
            },
            expected_guard.clone(),
        )
        .map_err(|_| Error::InvalidInput)?
        .with_request_fingerprint(fingerprint);
        let version_reader = versions.clone();
        let pointer_reader = pointer.clone();
        let build_request = || -> Result<DocumentRevisionCommitRequest, Error> {
            if current.as_ref() != expected.as_ref() {
                return Err(Error::Conflict);
            }
            let documents = LocalDocumentRepository::with_body_policy(
                root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
                policy,
            );
            let live = documents
                .get_current_by_id(workspace, document)
                .map_err(|_| Error::RecoveryRequired)?;
            if expected.is_some() && live.is_none() {
                return Err(Error::RecoveryRequired);
            }
            if expected.is_none() && live.is_some() {
                return Err(Error::Conflict);
            }
            // A deleted identity still owns its immutable history; a fresh creation
            // cannot allocate revision one again or move its pointer before publication.
            if expected.is_none()
                && !version_reader
                    .list_history(
                        workspace,
                        document,
                        HistoryPageRequest::first(1).map_err(|_| Error::InvalidInput)?,
                    )
                    .map_err(|_| Error::RecoveryRequired)?
                    .entries()
                    .is_empty()
            {
                return Err(Error::Conflict);
            }
            if let Some(live) = live {
                let old = version_reader
                    .get_guarded_version_snapshot(
                        workspace,
                        document,
                        expected.as_ref().ok_or(Error::Conflict)?,
                    )
                    .map_err(|_| Error::RecoveryRequired)?
                    .ok_or(Error::RecoveryRequired)?;
                if live.body() != old.body() {
                    return Err(Error::RecoveryRequired);
                }
            }
            if documents
                .get_current_by_path(workspace, &path)
                .map_err(|_| Error::RecoveryRequired)?
                .is_some_and(|record| record.document_id() != document)
            {
                return Err(Error::Conflict);
            }
            if version_reader
                .get_committed_version_record(workspace, document, &version)
                .map_err(|_| Error::RecoveryRequired)?
                .is_some()
            {
                return Err(Error::Conflict);
            }
            let revision =
                LocalDocumentRevisionNumberAllocator::new(&version_reader, &pointer_reader)
                    .allocate_next_revision(workspace, document, &expected_guard)
                    .map_err(|_| Error::Conflict)?;
            let created = LocalDocumentRevisionMetadataSource::new()
                .now_epoch_ms()
                .map_err(|_| Error::RecoveryRequired)?;
            let entry = VersionEntry::new(
                version.clone(),
                document.clone(),
                snapshot_ref.clone(),
                author.clone(),
                summary.clone(),
            )
            .and_then(|entry| entry.with_revision_number(revision))
            .and_then(|entry| entry.with_created_at_epoch_ms(created))
            .map_err(|_| Error::InvalidInput)?;
            let record = VersionRecord::new(
                entry,
                VersionSnapshot::with_attachment_state(
                    document.clone(),
                    snapshot_ref.clone(),
                    body.clone(),
                    attachments.clone(),
                ),
            )
            .map_err(|_| Error::InvalidInput)?;
            let request = DocumentRevisionCommitRequest::new(identity.clone(), record)
                .map_err(|_| Error::InvalidInput)?;
            Ok(request)
        };
        let mut journal =
            LocalDocumentOperationJournal::new(root.join(LOCAL_DOCUMENT_JOURNAL_ROOT));
        let existing = journal
            .load_operation(&operation)
            .map_err(|_| Error::RecoveryRequired)?;
        if let Some(existing) = existing {
            if existing.identity() != &identity {
                return Err(Error::Conflict);
            }
            if current.as_ref() != expected.as_ref() && current.as_ref() != Some(&version) {
                return Err(Error::RecoveryRequired);
            }
            let unprepared = existing.state() == DocumentOperationJournalState::Claimed
                && versions
                    .load_prepared(workspace, &operation)
                    .map_err(|_| Error::RecoveryRequired)?
                    .is_none();
            if unprepared {
                let request = build_request()?;
                RecoverDocumentRevisionOperationUsecase::new()
                    .execute(
                        operation,
                        &mut LegacyUnpreparedRevisionRecovery {
                            versions: &mut versions,
                            pointer: &mut pointer,
                            request,
                        },
                        &mut journal,
                    )
                    .map_err(|_| Error::RecoveryRequired)?;
            } else {
                RecoverDocumentRevisionOperationUsecase::new()
                    .execute(
                        operation,
                        &mut GuardedDocumentRevisionCommit::new(&mut versions, &mut pointer),
                        &mut journal,
                    )
                    .map_err(|_| Error::RecoveryRequired)?;
            }
        } else {
            let request = build_request()?;
            CommitDocumentRevisionUsecase::new()
                .execute(
                    request,
                    &mut GuardedDocumentRevisionCommit::new(&mut versions, &mut pointer),
                    &mut journal,
                )
                .map_err(|error| match error {
                    CommitDocumentRevisionError::CommitConflict
                    | CommitDocumentRevisionError::OperationConflict => Error::Conflict,
                    _ => Error::RecoveryRequired,
                })?;
        }
        if pointer
            .load_current_version(workspace, document)
            .map_err(|_| Error::RecoveryRequired)?
            .as_ref()
            != Some(&version)
        {
            return Err(Error::RecoveryRequired);
        }
        let record = versions
            .get_committed_version_record(workspace, document, &version)
            .map_err(|_| Error::RecoveryRequired)?
            .ok_or(Error::RecoveryRequired)?;
        ProjectCurrentDocumentAttachmentsUsecase::new()
            .execute(
                ProjectCurrentDocumentAttachmentsInput::new(
                    workspace.as_str(),
                    document.as_str(),
                    record.clone(),
                ),
                &mut LocalCurrentDocumentAttachmentProjection::new(root.clone()),
            )
            .map_err(|_| Error::RecoveryRequired)?;
        verify_ready_document_assets(root, workspace, document, &record)
            .map_err(|_| Error::RecoveryRequired)?;
        ProjectCurrentDocumentRevisionUsecase::new()
            .execute(
                ProjectCurrentDocumentRevisionInput::new(workspace.as_str(), path.as_str(), record),
                &mut LocalCurrentDocumentRevisionProjectionWriter::new(root.clone(), policy),
            )
            .map_err(|_| Error::RecoveryRequired)?;
        self.verify_current(&version, None, Some(path.as_str()))?;
        Ok(version)
    }

    /// Checks canonical-preferred pointer, snapshot/current body and returned title/path metadata
    /// under the retained leases. Rename may change metadata without changing snapshot body.
    /// Any mismatch/read failure is recovery-required, not successful mutation.
    pub fn verify_current(
        &self,
        expected: &VersionId,
        expected_title: Option<&str>,
        expected_path: Option<&str>,
    ) -> Result<(), LegacyDocumentMutationAuthorityError> {
        use LegacyDocumentMutationAuthorityError as Error;
        let authority = self.authority;
        let canonical = LocalCurrentDocumentVersionPointer::new(
            authority.root.join(LOCAL_DOCUMENT_POINTER_ROOT),
        )
        .load_current_version(&self.workspace, &self.document)
        .map_err(|_| Error::RecoveryRequired)?;
        let (pointer_root, version_root) = if canonical.is_some() {
            (LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT)
        } else {
            (LEGACY_POINTER_ROOT, LEGACY_VERSION_ROOT)
        };
        let pointer = LocalCurrentDocumentVersionPointer::new(authority.root.join(pointer_root))
            .load_current_version(&self.workspace, &self.document)
            .map_err(|_| Error::RecoveryRequired)?;
        if pointer.as_ref() != Some(expected) {
            return Err(Error::RecoveryRequired);
        }
        let snapshot = LocalVersionStore::with_body_policy(
            authority.root.join(version_root),
            authority.body_policy,
        )
        .get_guarded_version_snapshot(&self.workspace, &self.document, expected)
        .map_err(|_| Error::RecoveryRequired)?
        .ok_or(Error::RecoveryRequired)?;
        let current = LocalDocumentRepository::with_body_policy(
            authority.root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
            authority.body_policy,
        )
        .get_current_by_id(&self.workspace, &self.document)
        .map_err(|_| Error::RecoveryRequired)?
        .ok_or(Error::RecoveryRequired)?;
        if snapshot.document_id() != &self.document
            || current.document_id() != &self.document
            || current.body() != snapshot.body()
            || expected_title.is_some_and(|title| current.metadata().title().as_str() != title)
            || expected_path.is_some_and(|path| current.metadata().path().as_str() != path)
        {
            return Err(Error::RecoveryRequired);
        }
        Ok(())
    }
}
