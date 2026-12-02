//! Canonical creation retains Root→Doc authority through current and attachment projections.
//! Borrowed entrypoints require exact issuing-port identity and the same local namespace.

use std::path::PathBuf;

use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::local_current_document_attachment_projection::LocalCurrentDocumentAttachmentProjection;
use crate::local_document_asset_mutation_scope::{
    authorize_document_asset_scope, verify_ready_document_assets,
};
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_usecases::create_document_revision::{
    CreateDocumentRevisionError, CreateDocumentRevisionInput, CreateDocumentRevisionOutput,
    CreateDocumentRevisionUsecase,
};
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuard,
    WorkspaceAssetMutationScope,
};
use sha2::{Digest, Sha256};

use crate::guarded_document_revision_commit::GuardedDocumentRevisionCommit;
use crate::local_current_document_revision_projection::LocalCurrentDocumentRevisionProjectionWriter;
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_mutation_fingerprint::LocalDocumentMutationFingerprint;
use crate::local_document_mutation_lock::{LocalDocumentMutationGuard, LocalDocumentMutationLock};
use crate::local_document_operation_journal::LocalDocumentOperationJournal;
use crate::local_document_revision_metadata::{
    LocalDocumentRevisionMetadataSource, LocalDocumentRevisionNumberAllocator,
};
use crate::local_version_store::LocalVersionStore;

pub const LOCAL_DOCUMENT_VERSION_ROOT: &str = "document-versions";
pub const LOCAL_DOCUMENT_POINTER_ROOT: &str = "document-current-pointers";
pub const LOCAL_DOCUMENT_JOURNAL_ROOT: &str = "document-operation-journal-store";

pub struct LocalCreateDocumentRevisionRuntime {
    app_data_root: PathBuf,
    workspace_claims: LocalWorkspaceMutationClaim,
    attachments: LocalCurrentDocumentAttachmentProjection,
    usecase: CreateDocumentRevisionUsecase,
    fingerprint: LocalDocumentMutationFingerprint,
    metadata: LocalDocumentRevisionMetadataSource,
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    journal: LocalDocumentOperationJournal,
    projection: LocalCurrentDocumentRevisionProjectionWriter,
    mutation_lock: LocalDocumentMutationLock,
}

impl LocalCreateDocumentRevisionRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        let mutation_lock = LocalDocumentMutationLock::new(app_data_root.clone());
        Self {
            app_data_root: app_data_root.clone(),
            workspace_claims: LocalWorkspaceMutationClaim::new(app_data_root.clone()),
            attachments: LocalCurrentDocumentAttachmentProjection::new(app_data_root.clone()),
            usecase: CreateDocumentRevisionUsecase::new(body_policy),
            fingerprint: LocalDocumentMutationFingerprint::new(),
            metadata: LocalDocumentRevisionMetadataSource::new(),
            versions: LocalVersionStore::with_body_policy(
                app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                body_policy,
            ),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            journal: LocalDocumentOperationJournal::new(
                app_data_root.join(LOCAL_DOCUMENT_JOURNAL_ROOT),
            ),
            projection: LocalCurrentDocumentRevisionProjectionWriter::new(
                app_data_root,
                body_policy,
            ),
            mutation_lock,
        }
    }

    pub fn execute(
        &mut self,
        input: CreateDocumentRevisionInput,
    ) -> Result<CreateDocumentRevisionOutput, CreateDocumentRevisionError> {
        self.usecase.validate_input(&input)?;
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| CreateDocumentRevisionError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| CreateDocumentRevisionError::InvalidInput)?;
        if self.app_data_root.as_os_str().is_empty() {
            return Err(CreateDocumentRevisionError::InvalidInput);
        }
        let claims = self.workspace_claims.clone();
        let root_guard = AcquireWorkspaceAssetMutationGuardUsecase::new()
            .execute(
                &workspace_id,
                WorkspaceAssetMutationScope::Targets(&[]),
                &claims,
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
        let guard = self
            .mutation_lock
            .acquire(&workspace_id, &document_id)
            .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
        self.execute_with_guards(input, &guard, &root_guard, &claims)
    }

    /// Borrows exact same-root Root→Doc leases; keeps all projections within their lifetime.
    /// An obsolete committed replay returns RecoveryRequired before projection effects when
    /// its version is no longer current, even if the latest attachment marker is missing.
    pub fn execute_with_guards(
        &mut self,
        input: CreateDocumentRevisionInput,
        guard: &LocalDocumentMutationGuard,
        root_guard: &WorkspaceAssetMutationGuard<'_>,
        origin: &LocalWorkspaceMutationClaim,
    ) -> Result<CreateDocumentRevisionOutput, CreateDocumentRevisionError> {
        self.usecase.validate_input(&input)?;
        let workspace_id = WorkspaceId::new(input.workspace_id())
            .map_err(|_| CreateDocumentRevisionError::InvalidInput)?;
        let document_id = DocumentId::new(input.document_id())
            .map_err(|_| CreateDocumentRevisionError::InvalidInput)?;
        if self.app_data_root.as_os_str().is_empty()
            || !guard.matches(&self.mutation_lock, &workspace_id, &document_id)
            || root_guard.workspace_id() != &workspace_id
            || !root_guard.was_acquired_from(origin)
            || !self.workspace_claims.shares_authority_with(origin)
        {
            return Err(CreateDocumentRevisionError::RecoveryRequired);
        }
        authorize_document_asset_scope(
            &self.app_data_root,
            &workspace_id,
            &document_id,
            root_guard,
            &[],
        )
        .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
        self.execute_locked(input, workspace_id, document_id)
    }

    fn execute_locked(
        &mut self,
        input: CreateDocumentRevisionInput,
        workspace_id: WorkspaceId,
        document_id: DocumentId,
    ) -> Result<CreateDocumentRevisionOutput, CreateDocumentRevisionError> {
        self.execute_locked_with_stage_observer(input, workspace_id, document_id, |_| {})
    }

    fn execute_locked_with_stage_observer(
        &mut self,
        input: CreateDocumentRevisionInput,
        workspace_id: WorkspaceId,
        document_id: DocumentId,
        mut observe: impl FnMut(&'static str),
    ) -> Result<CreateDocumentRevisionOutput, CreateDocumentRevisionError> {
        let version_reader = self.versions.clone();
        let pointer_reader = self.pointer.clone();
        let allocator = LocalDocumentRevisionNumberAllocator::new(&version_reader, &pointer_reader);
        let mut commit = GuardedDocumentRevisionCommit::new(&mut self.versions, &mut self.pointer);
        let output = self.usecase.execute(
            input,
            &self.fingerprint,
            &self.metadata,
            &self.metadata,
            &self.metadata,
            &allocator,
            &mut commit,
            &mut self.journal,
        )?;
        observe("canonical");
        let record = self
            .versions
            .get_committed_version_record(&workspace_id, &document_id, output.version_id())
            .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?
            .ok_or(CreateDocumentRevisionError::RecoveryRequired)?;
        if self
            .pointer
            .load_current_version(&workspace_id, &document_id)
            .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?
            .as_ref()
            != Some(output.version_id())
        {
            return Err(CreateDocumentRevisionError::RecoveryRequired);
        }
        observe("committed_readback");
        let attachments = &mut self.attachments;
        let current = &mut self.projection;
        let current_workspace = workspace_id.clone();
        let current_path = hidden_document_path(&document_id);
        let current_record = record.clone();
        // Independent derived snapshots; both retain the caller's Root→Doc leases.
        run_independent_create_projections(
            || ProjectCurrentDocumentAttachmentsUsecase::new().execute(
                ProjectCurrentDocumentAttachmentsInput::new(workspace_id.as_str(), document_id.as_str(), record.clone()),
                attachments,
            ).map(|_| ()).map_err(|_| CreateDocumentRevisionError::RecoveryRequired),
            move || ProjectCurrentDocumentRevisionUsecase::new().execute(
                ProjectCurrentDocumentRevisionInput::new(current_workspace.as_str(), &current_path, current_record),
                current,
            ).map(|_| ()).map_err(|_| CreateDocumentRevisionError::RecoveryRequired),
        )?;
        observe("projections");
        verify_ready_document_assets(&self.app_data_root, &workspace_id, &document_id, &record)
            .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
        observe("attachment_readback");
        Ok(output)
    }
}

fn hidden_document_path(document_id: &DocumentId) -> String {
    let digest = Sha256::digest(document_id.as_str().as_bytes());
    format!("notes/{digest:x}.md")
}

fn run_independent_create_projections(
    attachments: impl FnOnce() -> Result<(), CreateDocumentRevisionError>,
    current: impl FnOnce() -> Result<(), CreateDocumentRevisionError> + Send,
) -> Result<(), CreateDocumentRevisionError> {
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new().spawn_scoped(scope, current)
            .map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
        let attachment_result = attachments();
        let current_result = worker.join().map_err(|_| CreateDocumentRevisionError::RecoveryRequired);
        // Join on every result; no worker may outlive mutation authority.
        attachment_result?;
        current_result?
    })
}

#[cfg(test)]
mod create_stage_diagnostics {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn create_projection_pair_overlaps_and_joins_before_success() {
        use std::sync::{atomic::{AtomicBool, Ordering}, mpsc};
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let finished = AtomicBool::new(false);
        let worker_finished = &finished;
        let result = run_independent_create_projections(
            || {
                let overlapping = started_rx.recv_timeout(std::time::Duration::from_secs(1)).is_ok();
                let _ = release_tx.send(());
                if overlapping { Ok(()) } else { Err(CreateDocumentRevisionError::RecoveryRequired) }
            },
            move || {
                started_tx.send(()).map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
                release_rx.recv_timeout(std::time::Duration::from_secs(1)).map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
                worker_finished.store(true, Ordering::SeqCst);
                Ok(())
            },
        );
        assert_eq!(result, Ok(()));
        assert!(finished.load(Ordering::SeqCst));
    }

    #[test]
    fn create_projection_pair_attachment_failure_still_joins_current() {
        use std::sync::{atomic::{AtomicBool, Ordering}, mpsc};
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let finished = AtomicBool::new(false);
        let worker_finished = &finished;
        let result = run_independent_create_projections(
            || {
                let _ = started_rx.recv_timeout(std::time::Duration::from_secs(1));
                let _ = release_tx.send(());
                Err(CreateDocumentRevisionError::RecoveryRequired)
            },
            move || {
                started_tx.send(()).map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
                release_rx.recv_timeout(std::time::Duration::from_secs(1)).map_err(|_| CreateDocumentRevisionError::RecoveryRequired)?;
                worker_finished.store(true, Ordering::SeqCst);
                Ok(())
            },
        );
        assert_eq!(result, Err(CreateDocumentRevisionError::RecoveryRequired));
        assert!(finished.load(Ordering::SeqCst));
    }

    const STAGES: [&str; 4] = ["canonical", "committed_readback", "projections", "attachment_readback"];

    struct Root(PathBuf);
    impl Root {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("cabinet-create-stage-diagnostic-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Root {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    fn run_create(runtime: &mut LocalCreateDocumentRevisionRuntime, sequence: usize, observe: impl FnMut(&'static str)) -> Result<CreateDocumentRevisionOutput, CreateDocumentRevisionError> {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
        let identity = format!("quick-capture-{timestamp}-{sequence}");
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new(&format!("document-{identity}")).unwrap();
        let input = CreateDocumentRevisionInput::new(
            &format!("operation-{identity}"), workspace.as_str(), document.as_str(),
            "# Fast capture\ncontent", "quick-capture", "Quick capture",
        );
        run_create_input(runtime, input, observe)
    }

    fn run_create_input(runtime: &mut LocalCreateDocumentRevisionRuntime, input: CreateDocumentRevisionInput, mut observe: impl FnMut(&'static str)) -> Result<CreateDocumentRevisionOutput, CreateDocumentRevisionError> {
        let workspace = WorkspaceId::new(input.workspace_id()).unwrap();
        let document = DocumentId::new(input.document_id()).unwrap();
        runtime.usecase.validate_input(&input)?;
        let origin = runtime.workspace_claims.clone();
        let reservations = DurableAssetOriginalDeletionOperationRepository::new(runtime.app_data_root.clone());
        let root_guard = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
            &workspace, WorkspaceAssetMutationScope::Targets(&[]), &origin, &reservations,
        ).unwrap();
        let doc_guard = runtime.mutation_lock.acquire(&workspace, &document).unwrap();
        assert!(doc_guard.matches(&runtime.mutation_lock, &workspace, &document));
        assert_eq!(root_guard.workspace_id(), &workspace);
        assert!(root_guard.was_acquired_from(&origin));
        assert!(runtime.workspace_claims.shares_authority_with(&origin));
        authorize_document_asset_scope(&runtime.app_data_root, &workspace, &document, &root_guard, &[]).unwrap();
        // Both leases remain alive through the unchanged private create body.
        observe("measurement_start");
        runtime.execute_locked_with_stage_observer(input, workspace, document, observe)
    }

    #[test]
    fn create_stage_observer_reports_actual_publication_order() {
        let root = Root::new();
        let mut runtime = LocalCreateDocumentRevisionRuntime::new(root.0.clone(), DocumentBodyPolicy::new(65_536).unwrap());
        let mut stages = Vec::new();
        run_create(&mut runtime, 1, |stage| { if stage != "measurement_start" { stages.push(stage); } }).unwrap();
        assert_eq!(stages, STAGES);
    }

    #[test]
    fn create_projection_pair_partial_failure_is_unknown_and_reopens_same_version() {
        use crate::local_current_asset_reference_reader::LocalCurrentAssetReferenceReader;
        use crate::local_current_document_attachment_projection::LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT;
        use crate::local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT;
        use crate::local_document_repository::LocalDocumentRepository;
        use cabinet_domain::asset::AssetId;
        use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReader;
        use cabinet_ports::document_repository::DocumentRepository;
        use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};

        let root = Root::new();
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new("partial-pair-document").unwrap();
        let input = || CreateDocumentRevisionInput::new(
            "partial-pair-operation", workspace.as_str(), document.as_str(),
            "# Partial pair", "local-user", "Create",
        );
        let policy = DocumentBodyPolicy::new(65_536).unwrap();
        let mut runtime = LocalCreateDocumentRevisionRuntime::new(root.0.clone(), policy);
        let blocker = root.0.join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT);
        let result = run_create_input(&mut runtime, input(), |stage| {
            if stage == "committed_readback" {
                assert!(!blocker.exists());
                std::fs::write(&blocker, b"synthetic occupied namespace").unwrap();
            }
        });
        assert_eq!(result.unwrap_err(), CreateDocumentRevisionError::RecoveryRequired);
        assert_eq!(std::fs::read(&blocker).unwrap(), b"synthetic occupied namespace");
        let version = runtime.pointer.load_current_version(&workspace, &document).unwrap().unwrap();
        let record = runtime.versions.get_committed_version_record(&workspace, &document, &version).unwrap().unwrap();
        assert!(verify_ready_document_assets(&root.0, &workspace, &document, &record).is_err());
        let current = LocalDocumentRepository::new(root.0.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT));
        assert_eq!(current.get_current_by_id(&workspace, &document).unwrap().unwrap().body().as_str(), "# Partial pair");
        let references = LocalCurrentAssetReferenceReader::new(root.0.clone());
        let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
        assert!(references.read_current_reference_counts(&workspace, &asset).is_err(), "partial publication is Unknown, never zero-reference deletion authority");
        drop(runtime);
        // Remove only the exact synthetic obstruction; retain all committed data.
        std::fs::remove_file(&blocker).unwrap();
        assert!(references.read_current_reference_counts(&workspace, &asset).is_err(), "missing Ready remains Unknown after removing the obstruction");
        let output = LocalCreateDocumentRevisionRuntime::new(root.0.clone(), policy).execute(input()).unwrap();
        assert_eq!(output.version_id(), &version);
        assert!(verify_ready_document_assets(&root.0, &workspace, &document, &record).is_ok());
        assert!(references.read_current_reference_counts(&workspace, &asset).is_ok());
        let history = LocalVersionStore::new(root.0.join(LOCAL_DOCUMENT_VERSION_ROOT))
            .list_history(&workspace, &document, HistoryPageRequest::first(10).unwrap()).unwrap();
        assert_eq!(history.entries().len(), 1, "same operation repairs projections without another version");
        assert_eq!(current.get_current_by_id(&workspace, &document).unwrap().unwrap().body().as_str(), "# Partial pair");
    }

    #[test]
    fn create_projection_pair_worker_error_and_panic_are_not_success() {
        use std::sync::atomic::{AtomicBool, Ordering};
        for panic_worker in [false, true] {
            let main_finished = AtomicBool::new(false);
            let result = run_independent_create_projections(
                || { main_finished.store(true, Ordering::SeqCst); Ok(()) },
                move || {
                    if panic_worker { panic!("synthetic projection worker failure"); }
                    Err(CreateDocumentRevisionError::RecoveryRequired)
                },
            );
            assert_eq!(result, Err(CreateDocumentRevisionError::RecoveryRequired));
            assert!(main_finished.load(Ordering::SeqCst));
        }
    }

    #[test]
    #[ignore = "explicit development-only create stage timing; not a performance acceptance gate"]
    fn create_publication_stage_diagnostic() {
        use std::time::Instant;
        const WARMUP: usize = 20;
        const SAMPLES: usize = 200;
        let root = Root::new();
        let mut runtime = LocalCreateDocumentRevisionRuntime::new(root.0.clone(), DocumentBodyPolicy::new(65_536).unwrap());
        let mut times: [Vec<u128>; 4] = std::array::from_fn(|_| Vec::with_capacity(SAMPLES));
        let mut totals = Vec::with_capacity(SAMPLES);
        for iteration in 0..WARMUP + SAMPLES {
            let mut started = None;
            let mut previous = None;
            let mut index = 0;
            run_create(&mut runtime, iteration + 1, |stage| {
                let now = Instant::now();
                if stage == "measurement_start" {
                    assert!(started.is_none());
                    started = Some(now);
                    previous = Some(now);
                    return;
                }
                assert_eq!(stage, STAGES[index]);
                if iteration >= WARMUP {
                    times[index].push(now.duration_since(previous.unwrap()).as_micros());
                    if index == STAGES.len() - 1 { totals.push(now.duration_since(started.unwrap()).as_micros()); }
                }
                previous = Some(now);
                index += 1;
            }).unwrap();
            assert_eq!(index, STAGES.len());
        }
        for (stage, values) in STAGES.iter().zip(times.iter_mut()) {
            assert_eq!(values.len(), SAMPLES);
            values.sort_unstable();
            eprintln!("DEV create.stage name={} median_us={} p95_us={} max_us={} warmup={WARMUP} samples={SAMPLES} diagnostic_only=true", stage,
                values[SAMPLES / 2], values[(SAMPLES * 95).div_ceil(100) - 1], values[SAMPLES - 1]);
        }
        assert_eq!(totals.len(), SAMPLES);
        totals.sort_unstable();
        eprintln!("DEV create.total median_us={} p95_us={} max_us={} warmup={WARMUP} samples={SAMPLES} build={} admission=excluded diagnostic_only=true",
            totals[SAMPLES / 2], totals[(SAMPLES * 95).div_ceil(100) - 1], totals[SAMPLES - 1], if cfg!(debug_assertions) { "debug" } else { "release" });
    }
}
