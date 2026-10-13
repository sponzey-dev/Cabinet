//! Explicit test-only timing of unchanged real capture ports. No production logging.
use super::*;
use std::{cell::RefCell, collections::BTreeMap, time::Instant};
use cabinet_domain::capture_note::{CaptureInboxMetadata, CaptureMetadataRevision, CaptureNoteOperationState, CaptureOrigin, CaptureTimestamp};
use cabinet_domain::document::{DocumentBody, DocumentId};
use cabinet_domain::document_revision::DocumentOperationId;
use cabinet_ports::capture_inbox_metadata::*;
use cabinet_ports::capture_note_draft::CaptureNoteDraft;
use cabinet_ports::capture_note_journal::*;
use cabinet_ports::capture_note_operation_state::*;
use cabinet_usecases::capture_note_execution::{CaptureNoteInput, CaptureNoteUsecase};
use cabinet_usecases::workspace_asset_mutation_guard::{AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationScope};
use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;

type Metrics = RefCell<BTreeMap<&'static str, (usize, u128)>>;
const GROUPS: [&str; 6] = ["journal", "lifecycle", "metadata", "commit", "handoff", "readback"];
const BODY: &str = "# Fast capture\ncontent";

fn measure<R>(metrics: &Metrics, group: &'static str, action: impl FnOnce() -> R) -> R {
    let started = Instant::now();
    let result = action();
    let elapsed = started.elapsed().as_micros();
    let mut values = metrics.borrow_mut();
    let entry = values.entry(group).or_default();
    entry.0 += 1;
    entry.1 += elapsed;
    result
}

struct Timed<'a, T> { inner: T, metrics: &'a Metrics }

impl<T: CaptureNoteJournalPort> CaptureNoteJournalPort for Timed<'_, T> {
    fn claim(&mut self, record: CaptureNoteJournalRecord) -> Result<CaptureNoteJournalClaim, CaptureNoteJournalError> {
        measure(self.metrics, "journal", || self.inner.claim(record))
    }
}

impl<T: CaptureNoteOperationStatePort> CaptureNoteOperationStatePort for Timed<'_, T> {
    fn create(&mut self, record: CaptureNoteOperationStateRecord) -> Result<CaptureNoteOperationStateUpsert, CaptureNoteOperationStateRepositoryError> {
        measure(self.metrics, "lifecycle", || self.inner.create(record))
    }
    fn load(&self, workspace: &WorkspaceId, operation: &DocumentOperationId) -> Result<Option<CaptureNoteOperationStateRecord>, CaptureNoteOperationStateRepositoryError> {
        measure(self.metrics, "lifecycle", || self.inner.load(workspace, operation))
    }
    fn compare_and_replace(&mut self, workspace: &WorkspaceId, operation: &DocumentOperationId, expected: CaptureNoteOperationState, replacement: CaptureNoteOperationStateRecord) -> Result<CaptureNoteOperationStateCompareAndReplace, CaptureNoteOperationStateRepositoryError> {
        measure(self.metrics, "lifecycle", || self.inner.compare_and_replace(workspace, operation, expected, replacement))
    }
}

impl<T: CaptureInboxMetadataRepositoryPort> CaptureInboxMetadataRepositoryPort for Timed<'_, T> {
    fn create_pending(&mut self, workspace: &WorkspaceId, metadata: CaptureInboxMetadata) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        measure(self.metrics, "metadata", || self.inner.create_pending(workspace, metadata))
    }
    fn load_current(&self, workspace: &WorkspaceId, document: &DocumentId) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        measure(self.metrics, "metadata", || self.inner.load_current(workspace, document))
    }
    fn compare_and_replace(&mut self, workspace: &WorkspaceId, document: &DocumentId, expected: CaptureMetadataRevision, replacement: CaptureInboxMetadata) -> Result<CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError> {
        measure(self.metrics, "metadata", || self.inner.compare_and_replace(workspace, document, expected, replacement))
    }
}

impl<T: CaptureNoteDocumentCommitPort> CaptureNoteDocumentCommitPort for Timed<'_, T> {
    fn commit_canonical_markdown(&mut self, request: CaptureNoteDocumentCommitRequest) -> Result<CaptureNoteCommittedDocument, CaptureNoteExecutionError> {
        measure(self.metrics, "commit", || self.inner.commit_canonical_markdown(request))
    }
}
impl<T: CaptureNoteProjectionHandoffPort> CaptureNoteProjectionHandoffPort for Timed<'_, T> {
    fn handoff_projection(&mut self, workspace: &WorkspaceId, facts: &CaptureFacts, committed: &CaptureNoteCommittedDocument) -> Result<(), CaptureNoteExecutionError> {
        measure(self.metrics, "handoff", || self.inner.handoff_projection(workspace, facts, committed))
    }
}
impl<T: CaptureNoteCanonicalReadbackPort> CaptureNoteCanonicalReadbackPort for Timed<'_, T> {
    fn verify_canonical_readback(&self, workspace: &WorkspaceId, facts: &CaptureFacts, committed: &CaptureNoteCommittedDocument) -> Result<CaptureNoteCanonicalReadback, CaptureNoteExecutionError> {
        measure(self.metrics, "readback", || self.inner.verify_canonical_readback(workspace, facts, committed))
    }
}

struct Root(PathBuf);
impl Root {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("cabinet-capture-port-diagnostic-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Root {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn run_capture(root: &Root, runtime: &mut LocalCaptureNoteExecutionRuntime, sequence: usize) -> (BTreeMap<&'static str, (usize, u128)>, u128) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    let identity = format!("quick-capture-{timestamp}-{sequence}");
    let facts = CaptureFacts::new(
        DocumentOperationId::new(&format!("operation-{identity}")).unwrap(),
        DocumentId::new(&format!("document-{identity}")).unwrap(),
        CaptureTimestamp::new(timestamp).unwrap(), CaptureOrigin::GlobalShortcut,
    );
    let policy = DocumentBodyPolicy::new(65_536).unwrap();
    let mut store = LocalCaptureNoteStore::new(root.0.clone());
    store.save_draft(&workspace, CaptureNoteDraft::new(facts.clone(), DocumentBody::new(BODY, policy).unwrap())).unwrap();
    let claims = LocalWorkspaceMutationClaim::new(root.0.clone());
    let reservations = DurableAssetOriginalDeletionOperationRepository::new(root.0.clone());
    let root_guard = AcquireWorkspaceAssetMutationGuardUsecase::new().execute(
        &workspace, WorkspaceAssetMutationScope::Targets(&[]), &claims, &reservations,
    ).unwrap();
    let doc_guard = LocalDocumentMutationLock::new(root.0.clone()).acquire(&workspace, facts.document_id()).unwrap();
    let claimed = runtime.with_guards(&doc_guard, &root_guard, &claims, &workspace, &facts).unwrap();
    let metrics = Metrics::default();
    let mut journal = Timed { inner: store.clone(), metrics: &metrics };
    let mut lifecycle = Timed { inner: store.clone(), metrics: &metrics };
    let mut metadata = Timed { inner: store.clone(), metrics: &metrics };
    let mut execution = Timed { inner: claimed, metrics: &metrics };
    let started = Instant::now();
    let output = CaptureNoteUsecase::new().execute(
        CaptureNoteInput::new("workspace-1", facts.clone(), BODY),
        &mut journal, &mut lifecycle, &mut metadata, &mut execution,
    ).unwrap();
    let total = started.elapsed().as_micros();
    assert_eq!(CaptureNoteOperationStatePort::load(&store, &workspace, facts.operation_id()).unwrap().unwrap().state(), CaptureNoteOperationState::Completed);
    let current = LocalDocumentRepository::with_body_policy(root.0.join("authoring-current"), policy).get_current_by_id(&workspace, facts.document_id()).unwrap().unwrap();
    assert_eq!(current.body().as_str(), BODY);
    let pointer = LocalCurrentDocumentVersionPointer::new(root.0.join(LOCAL_DOCUMENT_POINTER_ROOT));
    assert_eq!(pointer.load_current_version(&workspace, facts.document_id()).unwrap().as_ref(), Some(output.version_id()));
    store.discard_draft(&workspace).unwrap();
    let values = metrics.into_inner();
    for group in GROUPS { assert!(values[group].0 > 0); }
    for group in ["commit", "handoff", "readback"] { assert_eq!(values[group].0, 1); }
    (values, total)
}

#[test]
fn capture_port_diagnostic_delegates_real_guarded_execution() {
    let root = Root::new();
    let mut runtime = LocalCaptureNoteExecutionRuntime::new(root.0.clone(), DocumentBodyPolicy::new(65_536).unwrap());
    run_capture(&root, &mut runtime, 1);
}

#[test]
#[ignore = "explicit development-only actual-port timing; not a performance acceptance gate"]
fn usecase_port_stage_diagnostic() {
    const WARMUP: usize = 20;
    const SAMPLES: usize = 200;
    let root = Root::new();
    let mut runtime = LocalCaptureNoteExecutionRuntime::new(root.0.clone(), DocumentBodyPolicy::new(65_536).unwrap());
    let mut times: BTreeMap<&str, Vec<u128>> = BTreeMap::new();
    let mut counts: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for iteration in 0..WARMUP + SAMPLES {
        let (values, total) = run_capture(&root, &mut runtime, iteration + 1);
        if iteration >= WARMUP {
            for (group, (count, elapsed)) in values {
                times.entry(group).or_default().push(elapsed);
                counts.entry(group).or_default().push(count);
            }
            times.entry("total").or_default().push(total);
        }
    }
    for (group, values) in &mut times {
        assert_eq!(values.len(), SAMPLES);
        values.sort_unstable();
        eprintln!("DEV capture.port group={} median_us={} p95_us={} max_us={} samples={SAMPLES} warmup={WARMUP} diagnostic_only=true",
            group, values[SAMPLES / 2], values[(SAMPLES * 95).div_ceil(100) - 1], values[SAMPLES - 1]);
    }
    for (group, values) in counts {
        eprintln!("DEV capture.port.calls group={} min={} max={} samples={SAMPLES}", group, values.iter().min().unwrap(), values.iter().max().unwrap());
    }
}
