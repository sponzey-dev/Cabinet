// Platform integration benchmark: core measurement contract plus usecase execution.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use cabinet_core::performance::{
    MeasurementEnvironment, PerformanceFixtureProfile, PerformanceReport, PerformanceSample,
    PerformanceTarget,
};
use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentId};
use cabinet_domain::version::{
    AttachmentSnapshotState, DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId,
    VersionSummary,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::committed_version_record_reader::{
    CommittedVersionRecordReadError, CommittedVersionRecordReader,
};
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
};
use cabinet_ports::version_store::{VersionRecord, VersionSnapshot};
use cabinet_usecases::authoritative_document_diff::{
    CompareAuthoritativeDocumentRevisionsInput, CompareAuthoritativeDocumentRevisionsUsecase,
};
use cabinet_usecases::authoritative_restore_preview::{
    PreviewAuthoritativeDocumentRestoreInput, PreviewAuthoritativeDocumentRestoreUsecase,
};
use cabinet_usecases::document_diff::DiffComputation;

const P95_GOAL_MS: u64 = 300;
const WARMUP_COUNT: usize = 5;
const SAMPLE_COUNT: usize = 20;
const WORKSPACE_ID: &str = "workspace-standard";
const DOCUMENT_ID: &str = "document-standard";
const CURRENT_VERSION_ID: &str = "version-current";
const BASELINE_VERSION_ID: &str = "version-baseline";
const PREVIOUS_VERSION_ID: &str = "version-previous";

#[test]
fn standard_markdown_diff_and_restore_preview_paths_meet_p95_300ms_goal() {
    let pointer = FixedPointer::new(CURRENT_VERSION_ID);
    let versions = standard_versions();
    let compare = CompareAuthoritativeDocumentRevisionsUsecase::new();
    let preview = PreviewAuthoritativeDocumentRestoreUsecase::new();

    for _ in 0..WARMUP_COUNT {
        run_current_to_version(&compare, &pointer, &versions);
        run_version_to_version(&compare, &pointer, &versions);
        run_restore_preview(&preview, &pointer, &versions);
    }

    let mut samples = Vec::with_capacity(SAMPLE_COUNT * 3);
    let mut precise_samples = Vec::with_capacity(SAMPLE_COUNT * 3);
    for _ in 0..SAMPLE_COUNT {
        push_sample(
            &mut samples,
            &mut precise_samples,
            PerformanceTarget::CurrentToVersionDiff,
            || run_current_to_version(&compare, &pointer, &versions),
        );
        push_sample(
            &mut samples,
            &mut precise_samples,
            PerformanceTarget::VersionToVersionDiff,
            || run_version_to_version(&compare, &pointer, &versions),
        );
        push_sample(
            &mut samples,
            &mut precise_samples,
            PerformanceTarget::RestorePreview,
            || run_restore_preview(&preview, &pointer, &versions),
        );
    }

    let report = PerformanceReport::new(
        PerformanceFixtureProfile::medium(),
        MeasurementEnvironment::new(
            "local-standard-markdown",
            "five warm-ups and twenty samples for current/version diff and restore preview",
        ),
        samples,
    );
    for target in [
        PerformanceTarget::CurrentToVersionDiff,
        PerformanceTarget::VersionToVersionDiff,
        PerformanceTarget::RestorePreview,
    ] {
        assert_eq!(
            report
                .samples()
                .iter()
                .filter(|sample| sample.target() == target)
                .count(),
            SAMPLE_COUNT,
        );
        assert!(
            report.passes_ms_goal(target, P95_GOAL_MS),
            "{target:?} p95={:?}ms exceeded {P95_GOAL_MS}ms",
            report.p95_ms(target),
        );
        let p95_nanos = p95_nanos(&precise_samples, target);
        let budget_nanos = Duration::from_millis(P95_GOAL_MS).as_nanos();
        assert!(
            p95_nanos <= budget_nanos,
            "{target:?} precise p95={p95_nanos}ns exceeded {P95_GOAL_MS}ms"
        );
        println!(
            "document_diff_benchmark fixture=standard-markdown body_lines=1024 warmup={WARMUP_COUNT} samples={SAMPLE_COUNT} target={target:?} p95_ms={:.3} budget_ms={P95_GOAL_MS}",
            p95_nanos as f64 / 1_000_000.0,
        );
    }
}

fn run_current_to_version(
    usecase: &CompareAuthoritativeDocumentRevisionsUsecase,
    pointer: &FixedPointer,
    versions: &FixedCommittedReader,
) {
    let output = usecase
        .execute(
            CompareAuthoritativeDocumentRevisionsInput::current_to_version(
                WORKSPACE_ID,
                DOCUMENT_ID,
                BASELINE_VERSION_ID,
            ),
            pointer,
            versions,
        )
        .expect("current-to-version diff");
    assert_standard_changes(output.computation());
}

fn run_version_to_version(
    usecase: &CompareAuthoritativeDocumentRevisionsUsecase,
    pointer: &FixedPointer,
    versions: &FixedCommittedReader,
) {
    let output = usecase
        .execute(
            CompareAuthoritativeDocumentRevisionsInput::versions(
                WORKSPACE_ID,
                DOCUMENT_ID,
                PREVIOUS_VERSION_ID,
                CURRENT_VERSION_ID,
            ),
            pointer,
            versions,
        )
        .expect("version-to-version diff");
    assert_standard_changes(output.computation());
}

fn assert_standard_changes(computation: &DiffComputation) {
    let DiffComputation::Complete(diff) = computation else {
        panic!("standard diff must be complete");
    };
    assert_eq!(diff.added_count(), 2);
    assert_eq!(diff.removed_count(), 2);
    assert_eq!(diff.hunks().len(), 2);
}

fn run_restore_preview(
    usecase: &PreviewAuthoritativeDocumentRestoreUsecase,
    pointer: &FixedPointer,
    versions: &FixedCommittedReader,
) {
    let output = usecase
        .execute(
            PreviewAuthoritativeDocumentRestoreInput::new(
                WORKSPACE_ID,
                DOCUMENT_ID,
                BASELINE_VERSION_ID,
            ),
            pointer,
            versions,
        )
        .expect("restore preview");
    assert!(output.can_restore());
}

fn push_sample(
    samples: &mut Vec<PerformanceSample>,
    precise_samples: &mut Vec<(PerformanceTarget, u128)>,
    target: PerformanceTarget,
    operation: impl FnOnce(),
) {
    let started = Instant::now();
    operation();
    let elapsed = started.elapsed();
    samples.push(PerformanceSample::new(target, elapsed.as_millis() as u64));
    precise_samples.push((target, elapsed.as_nanos()));
}

fn p95_nanos(samples: &[(PerformanceTarget, u128)], target: PerformanceTarget) -> u128 {
    let mut elapsed = samples
        .iter()
        .filter(|(sample_target, _)| *sample_target == target)
        .map(|(_, elapsed_nanos)| *elapsed_nanos)
        .collect::<Vec<_>>();
    elapsed.sort_unstable();
    elapsed[(elapsed.len() * 95).div_ceil(100) - 1]
}

fn standard_versions() -> FixedCommittedReader {
    let mut reader = FixedCommittedReader::default();
    reader.insert(CURRENT_VERSION_ID, &standard_markdown("current", 251));
    reader.insert(PREVIOUS_VERSION_ID, &standard_markdown("previous", 139));
    reader.insert(BASELINE_VERSION_ID, &standard_markdown("baseline", 87));
    reader
}

fn standard_markdown(revision: &str, changed_line: usize) -> String {
    let mut body = String::from("# Standard performance document\n\n");
    for line in 0..1_024 {
        let marker = if line == changed_line {
            revision
        } else {
            "stable"
        };
        body.push_str(&format!(
            "{line:04} {marker} Korean Unicode line for deterministic diff sampling.\n"
        ));
    }
    body
}

struct FixedPointer {
    current: VersionId,
}

impl FixedPointer {
    fn new(version_id: &str) -> Self {
        Self {
            current: VersionId::new(version_id).expect("version id"),
        }
    }
}

impl CurrentDocumentVersionPointerPort for FixedPointer {
    fn load_current_version(
        &self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(Some(self.current.clone()))
    }

    fn compare_and_set_current_version(
        &mut self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
        _expected: Option<&VersionId>,
        _next: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        panic!("performance preview must not mutate the current pointer")
    }
}

#[derive(Default)]
struct FixedCommittedReader {
    records: HashMap<String, VersionRecord>,
}

impl FixedCommittedReader {
    fn insert(&mut self, version_id: &str, body: &str) {
        self.records
            .insert(version_id.to_string(), version_record(version_id, body));
    }
}

impl CommittedVersionRecordReader for FixedCommittedReader {
    fn get_committed_version_record(
        &self,
        _workspace_id: &WorkspaceId,
        _document_id: &DocumentId,
        version_id: &VersionId,
    ) -> Result<Option<VersionRecord>, CommittedVersionRecordReadError> {
        Ok(self.records.get(version_id.as_str()).cloned())
    }
}

fn version_record(version_id: &str, body: &str) -> VersionRecord {
    let document_id = DocumentId::new(DOCUMENT_ID).expect("document id");
    let snapshot_ref =
        DocumentSnapshotRef::new(&format!("snapshot-{version_id}")).expect("snapshot ref");
    let entry = VersionEntry::new(
        VersionId::new(version_id).expect("version id"),
        document_id.clone(),
        snapshot_ref.clone(),
        VersionAuthor::new("local-user").expect("author"),
        VersionSummary::new("Performance sample").expect("summary"),
    )
    .expect("version entry");
    let snapshot = VersionSnapshot::with_attachment_state(
        document_id,
        snapshot_ref,
        DocumentBody::new(
            body,
            DocumentBodyPolicy::new(128 * 1024).expect("body policy"),
        )
        .expect("body"),
        AttachmentSnapshotState::known(Vec::new()).expect("attachments"),
    );
    VersionRecord::new(entry, snapshot).expect("version record")
}
