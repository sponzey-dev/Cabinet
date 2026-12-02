use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::local_document_asset_mutation_scope::authorize_document_asset_scope;
use crate::local_document_mutation_lock::{LocalDocumentMutationGuard, LocalDocumentMutationLock};
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_domain::capture_note::CaptureFacts;
use cabinet_domain::document::DocumentBodyPolicy;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::capture_note_draft::CaptureNoteDraftPort;
use cabinet_ports::capture_note_execution::{
    CaptureNoteCanonicalReadback, CaptureNoteCanonicalReadbackPort, CaptureNoteCommittedDocument,
    CaptureNoteDocumentCommitPort, CaptureNoteDocumentCommitRequest, CaptureNoteExecutionError,
    CaptureNoteProjectionHandoffPort,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::projection_work_clock::{ProjectionWorkClock, ProjectionWorkClockError};
use cabinet_usecases::claim_capture_note::{CaptureNoteClaimInput, ClaimCaptureNoteUsecase};
use cabinet_usecases::create_document_revision::CreateDocumentRevisionInput;
use cabinet_usecases::document::DocumentChangeEvent;
use cabinet_usecases::document_link_catalog_projection::ApplyDocumentLinkCatalogChangeUsecase;
use cabinet_usecases::projection_work::EnqueueProjectionWorkUsecase;
use cabinet_usecases::reference_projection_fanout::ReindexReferenceDependentsUsecase;
use cabinet_usecases::workspace_asset_mutation_guard::WorkspaceAssetMutationGuard;
use cabinet_usecases::workspace_home_update::UpdateWorkspaceHomeProjectionUsecase;

use crate::durable_document_link_catalog::DurableDocumentLinkCatalog;
use crate::durable_local_link_index::DurableLocalLinkIndex;
use crate::durable_projection_work_repository::DurableProjectionWorkRepository;
use crate::local_capture_note_store::LocalCaptureNoteStore;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LocalCreateDocumentRevisionRuntime,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_workspace_home_projection::LocalWorkspaceHomeProjectionStore;

#[cfg(test)]
#[path = "local_capture_note_execution_runtime_diagnostics.rs"]
mod capture_port_diagnostics;

/// Bridges capture commits to the canonical revision and durable workspace projections.
///
/// Only `with_guards` scoped ports commit: exact same-root Root→Doc leases must span the
/// caller's lifecycle and metadata writes as well as commit, handoff and readback. Immutable
/// capture facts are durably claimed and canonical request fingerprints prevent changed-body
/// replay. The create runtime owns the canonical revision/current projection. The later handoff updates
/// Home recent documents, the current link catalog and relation references, then queues Search,
/// Links and Graph projection work; it is idempotent and performs no second document write. Any
/// handoff failure remains recoverable by retrying the capture operation. Canonical readback
/// compares against the still-pending private draft so recovery can be verified after process
/// restart without retaining or returning the body in a response.
pub struct LocalCaptureNoteExecutionRuntime {
    app_data_root: PathBuf,
    create: LocalCreateDocumentRevisionRuntime,
    current_documents: LocalDocumentRepository,
    current_versions: LocalCurrentDocumentVersionPointer,
    home_projection: LocalWorkspaceHomeProjectionStore,
    link_catalog: DurableDocumentLinkCatalog,
    links: DurableLocalLinkIndex,
    projection_work: DurableProjectionWorkRepository,
    drafts: LocalCaptureNoteStore,
}

impl LocalCaptureNoteExecutionRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        Self {
            app_data_root: app_data_root.clone(),
            create: LocalCreateDocumentRevisionRuntime::new(app_data_root.clone(), body_policy),
            current_documents: LocalDocumentRepository::with_body_policy(
                app_data_root.clone().join("authoring-current"),
                body_policy,
            ),
            current_versions: LocalCurrentDocumentVersionPointer::new(
                app_data_root.clone().join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            home_projection: LocalWorkspaceHomeProjectionStore::new(app_data_root.clone()),
            link_catalog: DurableDocumentLinkCatalog::new(app_data_root.clone()),
            links: DurableLocalLinkIndex::new(app_data_root.clone()),
            projection_work: DurableProjectionWorkRepository::new(app_data_root.clone()),
            drafts: LocalCaptureNoteStore::new(app_data_root),
        }
    }

    /// Validates exact same-root Root→Doc authority before capture lifecycle writes.
    /// The returned scoped ports borrow both leases through commit, handoff and readback;
    /// canonical create reuses these guards without acquiring a nested workspace claim.
    pub fn with_guards<'a, 'claim>(
        &'a mut self,
        document_guard: &'a LocalDocumentMutationGuard,
        root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
        origin: &'a LocalWorkspaceMutationClaim,
        workspace: &WorkspaceId,
        facts: &CaptureFacts,
    ) -> Result<ClaimedCaptureNoteExecution<'a, 'claim>, CaptureNoteExecutionError> {
        let scoped = ClaimedCaptureNoteExecution {
            runtime: self,
            document_guard,
            root_guard,
            origin,
        };
        scoped.validate(workspace, facts)?;
        Ok(scoped)
    }
}

/// Borrowed capture execution ports. Callers retain the leases across the whole usecase,
/// including its lifecycle and Inbox metadata effects, not just canonical creation.
pub struct ClaimedCaptureNoteExecution<'a, 'claim> {
    runtime: &'a mut LocalCaptureNoteExecutionRuntime,
    document_guard: &'a LocalDocumentMutationGuard,
    root_guard: &'a WorkspaceAssetMutationGuard<'claim>,
    origin: &'a LocalWorkspaceMutationClaim,
}

impl ClaimedCaptureNoteExecution<'_, '_> {
    fn validate(
        &self,
        workspace: &WorkspaceId,
        facts: &CaptureFacts,
    ) -> Result<(), CaptureNoteExecutionError> {
        let root = &self.runtime.app_data_root;
        if root.as_os_str().is_empty()
            || self.root_guard.workspace_id() != workspace
            || !self.root_guard.was_acquired_from(self.origin)
            || !LocalWorkspaceMutationClaim::new(root.clone()).shares_authority_with(self.origin)
            || !self.document_guard.matches(
                &LocalDocumentMutationLock::new(root.clone()),
                workspace,
                facts.document_id(),
            )
        {
            return Err(CaptureNoteExecutionError::CorruptedRecord);
        }
        authorize_document_asset_scope(root, workspace, facts.document_id(), self.root_guard, &[])
            .map_err(|_| CaptureNoteExecutionError::CorruptedRecord)
    }
}

impl CaptureNoteDocumentCommitPort for ClaimedCaptureNoteExecution<'_, '_> {
    fn commit_canonical_markdown(
        &mut self,
        request: CaptureNoteDocumentCommitRequest,
    ) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError> {
        self.validate(request.workspace_id(), request.facts())?;
        ClaimCaptureNoteUsecase::new()
            .execute(
                CaptureNoteClaimInput::new(
                    request.workspace_id().as_str(),
                    request.facts().clone(),
                ),
                &mut self.runtime.drafts,
            )
            .map_err(|_| CaptureNoteExecutionError::CorruptedRecord)?;
        let output = self
            .runtime
            .create
            .execute_with_guards(
                CreateDocumentRevisionInput::new(
                    request.facts().operation_id().as_str(),
                    request.workspace_id().as_str(),
                    request.facts().document_id().as_str(),
                    request.body().as_str(),
                    "quick-capture",
                    "Quick capture",
                ),
                self.document_guard,
                self.root_guard,
                self.origin,
            )
            .map_err(|_| CaptureNoteExecutionError::CommitUnavailable)?;
        Ok(CaptureNoteCommittedDocument::new(
            output.version_id().clone(),
            output.revision_number(),
        ))
    }
}

impl CaptureNoteProjectionHandoffPort for ClaimedCaptureNoteExecution<'_, '_> {
    fn handoff_projection(
        &mut self,
        workspace: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<(), CaptureNoteExecutionError> {
        self.validate(workspace, facts)?;
        self.runtime.handoff_projection(workspace, facts, committed)
    }
}

impl CaptureNoteCanonicalReadbackPort for ClaimedCaptureNoteExecution<'_, '_> {
    fn verify_canonical_readback(
        &self,
        workspace: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError> {
        self.validate(workspace, facts)?;
        self.runtime
            .verify_canonical_readback(workspace, facts, committed)
    }
}

impl CaptureNoteProjectionHandoffPort for LocalCaptureNoteExecutionRuntime {
    fn handoff_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<(), CaptureNoteExecutionError> {
        let current_version = self
            .current_versions
            .load_current_version(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        if current_version.as_ref() != Some(committed.version_id()) {
            return Err(CaptureNoteExecutionError::HandoffUnavailable);
        }
        let current = self
            .current_documents
            .get_current_by_id(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?
            .ok_or(CaptureNoteExecutionError::HandoffUnavailable)?;
        let event = DocumentChangeEvent::DocumentCreated {
            workspace_id: workspace_id.as_str().to_string(),
            document_id: facts.document_id().as_str().to_string(),
            version_id: committed.version_id().as_str().to_string(),
            title: current.metadata().title().as_str().to_string(),
            path: current.path().as_str().to_string(),
        };
        let home = UpdateWorkspaceHomeProjectionUsecase::new(100)
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        let current_documents = &self.current_documents;
        let home_projection = &mut self.home_projection;
        let link_catalog = &mut self.link_catalog;
        // Separate snapshots; neither consumes the other's output. Both remain
        // under the caller's retained Root→Doc, and join before queue effects.
        run_independent_capture_handoff(
            || home.execute(event.clone(), current_documents, home_projection)
                .map(|_| ()).map_err(|_| CaptureNoteExecutionError::HandoffUnavailable),
            || ApplyDocumentLinkCatalogChangeUsecase::new().execute(&event, link_catalog)
                .map(|_| ()).map_err(|_| CaptureNoteExecutionError::HandoffUnavailable),
        )?;
        ReindexReferenceDependentsUsecase::new()
            .execute(
                &event,
                &self.links,
                &self.current_versions,
                &mut self.projection_work,
            )
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        EnqueueProjectionWorkUsecase::new()
            .execute(
                event,
                &CaptureProjectionWorkClock,
                &mut self.projection_work,
            )
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        Ok(())
    }
}

struct CaptureProjectionWorkClock;

fn run_independent_capture_handoff(
    home: impl FnOnce() -> Result<(), CaptureNoteExecutionError>,
    catalog: impl FnOnce() -> Result<(), CaptureNoteExecutionError> + Send,
) -> Result<(), CaptureNoteExecutionError> {
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new().spawn_scoped(scope, catalog)
            .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
        let home_result = home();
        let catalog_result = worker.join().map_err(|_| CaptureNoteExecutionError::HandoffUnavailable);
        // Join on every result; a partial pair is retried with the same version
        // and does not advance reindex/queue or the lifecycle checkpoint.
        home_result?;
        catalog_result?
    })
}

#[cfg(test)]
mod handoff_pair_tests {
    use super::*;
    use std::sync::{atomic::{AtomicBool, Ordering}, mpsc};

    #[test]
    fn independent_capture_handoff_overlaps_and_joins_before_return() {
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let finished = AtomicBool::new(false);
        let finished_catalog = &finished;
        let result = run_independent_capture_handoff(
            || {
                let started = started_rx.recv_timeout(std::time::Duration::from_secs(1)).is_ok();
                let _ = release_tx.send(());
                if started { Ok(()) } else { Err(CaptureNoteExecutionError::HandoffUnavailable) }
            },
            move || {
                let _ = started_tx.send(());
                release_rx.recv_timeout(std::time::Duration::from_secs(1))
                    .map_err(|_| CaptureNoteExecutionError::HandoffUnavailable)?;
                finished_catalog.store(true, Ordering::SeqCst);
                Ok(())
            },
        );
        assert!(result.is_ok(), "independent full publications must overlap");
        assert!(finished.load(Ordering::SeqCst), "no reader/writer may outlive handoff authority");
    }

    #[test]
    fn independent_capture_handoff_home_error_joins_catalog() {
        let (release_tx, release_rx) = mpsc::channel();
        let finished = AtomicBool::new(false);
        let finished_catalog = &finished;
        let result = run_independent_capture_handoff(
            || { release_tx.send(()).unwrap(); Err(CaptureNoteExecutionError::HandoffUnavailable) },
            move || { release_rx.recv().unwrap(); finished_catalog.store(true, Ordering::SeqCst); Ok(()) },
        );
        assert!(matches!(result, Err(CaptureNoteExecutionError::HandoffUnavailable)));
        assert!(finished.load(Ordering::SeqCst));
    }

    #[test]
    fn independent_capture_handoff_catalog_error_is_not_success() {
        let finished = AtomicBool::new(false);
        let result = run_independent_capture_handoff(
            || { finished.store(true, Ordering::SeqCst); Ok(()) },
            || Err(CaptureNoteExecutionError::HandoffUnavailable),
        );
        assert!(matches!(result, Err(CaptureNoteExecutionError::HandoffUnavailable)));
        assert!(finished.load(Ordering::SeqCst));
    }

    #[test]
    fn independent_capture_handoff_catalog_panic_is_typed_failure() {
        let result = run_independent_capture_handoff(|| Ok(()), || panic!("synthetic catalog failure"));
        assert!(matches!(result, Err(CaptureNoteExecutionError::HandoffUnavailable)));
    }
}

impl ProjectionWorkClock for CaptureProjectionWorkClock {
    fn now_epoch_ms(&self) -> Result<u64, ProjectionWorkClockError> {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ProjectionWorkClockError::Unavailable)?;
        elapsed
            .as_millis()
            .try_into()
            .map_err(|_| ProjectionWorkClockError::InvalidTime)
    }
}

impl CaptureNoteCanonicalReadbackPort for LocalCaptureNoteExecutionRuntime {
    fn verify_canonical_readback(
        &self,
        workspace_id: &WorkspaceId,
        facts: &CaptureFacts,
        committed: &CaptureNoteCommittedDocument,
    ) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError> {
        let expected_draft = self
            .drafts
            .load_draft(workspace_id)
            .map_err(|_| CaptureNoteExecutionError::ReadbackUnavailable)?;
        let Some(expected_draft) = expected_draft else {
            return Ok(CaptureNoteCanonicalReadback::Missing);
        };
        if expected_draft.facts() != facts {
            return Ok(CaptureNoteCanonicalReadback::Mismatched);
        }
        let current_version = self
            .current_versions
            .load_current_version(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::ReadbackUnavailable)?;
        if current_version.as_ref() != Some(committed.version_id()) {
            return Ok(CaptureNoteCanonicalReadback::Mismatched);
        }
        let current = self
            .current_documents
            .get_current_by_id(workspace_id, facts.document_id())
            .map_err(|_| CaptureNoteExecutionError::ReadbackUnavailable)?;
        Ok(match current {
            Some(current) if current.body() == expected_draft.body() => {
                CaptureNoteCanonicalReadback::Verified
            }
            Some(_) => CaptureNoteCanonicalReadback::Mismatched,
            None => CaptureNoteCanonicalReadback::Missing,
        })
    }
}
