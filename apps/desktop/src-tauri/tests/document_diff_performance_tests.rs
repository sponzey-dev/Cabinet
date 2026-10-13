use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentDiffDataDto, DesktopDocumentDiffRequestDto, DesktopDocumentDiffRuntime,
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const BODY_LINES: usize = 1024;
const MAX_BODY_BYTES: usize = 64 * 1024;
const WARMUP_COUNT: usize = 20;
const SAMPLE_COUNT: usize = 200;
const P95_BUDGET: Duration = Duration::from_millis(300);

#[test]
fn diff_measurement_uses_exact_200_sample_nearest_rank() {
    let samples = (0..SAMPLE_COUNT)
        .rev()
        .map(|n| Duration::from_nanos(n as u64))
        .collect();
    assert_eq!(p95(samples), Duration::from_nanos(189));
}

#[test]
#[ignore = "release-only Native standard diff/restore-preview p95 acceptance evidence"]
fn native_standard_diff_and_restore_preview_meet_release_p95_without_writes() {
    assert!(
        !cfg!(debug_assertions),
        "acceptance requires a release build"
    );
    let root = TempRoot::new();
    let old_body = standard_body(false);
    let current_body = standard_body(true);
    for body in [&old_body, &current_body] {
        assert_eq!(body.lines().count(), BODY_LINES);
        assert!(body.len() <= MAX_BODY_BYTES);
    }
    let writer = DesktopDocumentMutationRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("mutation runtime");
    let created = writer.execute(DesktopDocumentMutationRequestDto::Create {
        operation_id: "diff-performance-create".into(),
        workspace_id: "workspace-1".into(),
        document_id: "diff-performance-document".into(),
        body: old_body,
        author: "local-user".into(),
        summary: "Created".into(),
    });
    assert!(created.ok, "fixture create failed");
    let old_version = created.data.expect("create data").current_version_id;
    let updated = writer.execute(DesktopDocumentMutationRequestDto::Update {
        operation_id: "diff-performance-update".into(),
        workspace_id: "workspace-1".into(),
        document_id: "diff-performance-document".into(),
        expected_current_version_id: old_version.clone(),
        body: current_body.clone(),
        author: "local-user".into(),
        summary: "Updated".into(),
    });
    assert!(updated.ok, "fixture update failed");
    let current_version = updated.data.expect("update data").current_version_id;
    drop(writer);

    let diff = DesktopDocumentDiffRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("default-policy reopened diff runtime");
    let authoring = DesktopDocumentAuthoringRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("default-policy reopened restore preview runtime");
    let before = snapshot_tree(&root.path);
    assert!(!before.is_empty(), "durable fixture must exist");
    let mut samples = [Vec::new(), Vec::new(), Vec::new()];
    for ordinal in 0..(WARMUP_COUNT + SAMPLE_COUNT) {
        let started = Instant::now();
        let response = diff.execute(DesktopDocumentDiffRequestDto::CurrentToVersion {
            workspace_id: "workspace-1".into(),
            document_id: "diff-performance-document".into(),
            version_token: old_version.clone(),
        });
        let elapsed = started.elapsed();
        assert!(response.ok, "current/version diff failed");
        verify_diff(
            &response.data.expect("diff data"),
            &current_version,
            &old_version,
            true,
        );
        if ordinal >= WARMUP_COUNT {
            samples[0].push(elapsed);
        }

        let started = Instant::now();
        let response = diff.execute(DesktopDocumentDiffRequestDto::Versions {
            workspace_id: "workspace-1".into(),
            document_id: "diff-performance-document".into(),
            left_version_token: old_version.clone(),
            right_version_token: current_version.clone(),
        });
        let elapsed = started.elapsed();
        assert!(response.ok, "version/version diff failed");
        verify_diff(
            &response.data.expect("diff data"),
            &old_version,
            &current_version,
            false,
        );
        if ordinal >= WARMUP_COUNT {
            samples[1].push(elapsed);
        }

        let started = Instant::now();
        let response = authoring.execute(DesktopDocumentAuthoringRequestDto::PreviewRestore {
            workspace_id: "workspace-1".into(),
            document_id: "diff-performance-document".into(),
            target_version_id: old_version.clone(),
        });
        let elapsed = started.elapsed();
        assert!(response.ok, "restore preview failed");
        let data = response.data.expect("preview data");
        assert_eq!(data.kind, "restore_preview");
        assert_eq!(data.can_restore, Some(true));
        assert!(data.target_version_id.as_deref() == Some(old_version.as_str()));
        assert!(data.expected_current_version_id.as_deref() == Some(current_version.as_str()));
        assert!(data.missing_asset_labels.is_empty());
        verify_diff(
            &data.restore_diff.expect("complete preview diff"),
            &current_version,
            &old_version,
            true,
        );
        if ordinal >= WARMUP_COUNT {
            samples[2].push(elapsed);
        }
    }
    for (target, samples) in ["current_version", "version_version", "restore_preview"]
        .into_iter()
        .zip(samples)
    {
        let latency = p95(samples);
        println!(
            "native_document_diff target={target} build=release serial=true documents=1 versions=2 body_lines={BODY_LINES} warmup={WARMUP_COUNT} samples={SAMPLE_COUNT} p95_ms={:.3} budget_ms=300",
            latency.as_secs_f64() * 1000.0
        );
        assert!(latency <= P95_BUDGET, "{target} p95 exceeded 300ms");
    }
    drop(diff);
    drop(authoring);
    let query = DesktopDocumentQueryRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("query readback runtime");
    let current = query.execute(DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(),
        document_id: "diff-performance-document".into(),
    });
    assert!(current.ok, "current readback failed");
    let current = current.data.expect("current readback");
    assert_eq!(current.revision_number, Some(2));
    assert!(current.current_version_token.as_deref() == Some(current_version.as_str()));
    assert!(current.body.as_deref() == Some(current_body.as_str()));
    let history = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".into(),
        document_id: "diff-performance-document".into(),
        cursor: None,
        limit: 20,
    });
    assert!(history.ok, "history readback failed");
    let history = history.data.expect("history readback");
    assert_eq!(history.entries.len(), 2);
    assert!(!history.has_more);
    assert!(history.entries[0].version_token == old_version);
    assert!(history.entries[1].version_token == current_version);
    drop(query);
    assert!(
        snapshot_tree(&root.path) == before,
        "diff/preview must preserve all fixture directories, files and bytes"
    );
    root.cleanup();
}

fn verify_diff(data: &DesktopDocumentDiffDataDto, left: &str, right: &str, restoring: bool) {
    assert_eq!(data.kind, "complete");
    assert!(data.left_version_token == left && data.right_version_token == right);
    assert!(data.limit_reason.is_none());
    assert_eq!(data.added_count, 2);
    assert_eq!(data.removed_count, 2);
    assert_eq!(
        data.hunks.len(),
        2,
        "unchanged intervening lines must not become edits"
    );
    let title = data.title_delta.as_ref().expect("title delta");
    assert_eq!(title.kind, "changed");
    let (before, after) = if restoring {
        ("Diff performance current", "Diff performance old")
    } else {
        ("Diff performance old", "Diff performance current")
    };
    assert_eq!(title.before.as_deref(), Some(before));
    assert_eq!(title.after.as_deref(), Some(after));
    assert_eq!(data.attachment_diff.kind, "known");
    assert!(data.attachment_diff.added.is_empty() && data.attachment_diff.removed.is_empty());
    assert!(data.attachment_diff.relabeled.is_empty());
    assert_eq!(data.attachment_diff.unchanged_count, 0);
}

fn standard_body(current: bool) -> String {
    let title = if current { "current" } else { "old" };
    let mut body = format!("# Diff performance {title}\n");
    for line in 1..BODY_LINES {
        if current && line == 512 {
            body.push_str("0512 changed 한글 Unicode🙂\n");
        } else {
            body.push_str(&format!("{line:04} 한글 Unicode🙂\n"));
        }
    }
    body
}

fn p95(mut samples: Vec<Duration>) -> Duration {
    assert_eq!(
        samples.len(),
        SAMPLE_COUNT,
        "all measured samples are required"
    );
    samples.sort_unstable();
    samples[(SAMPLE_COUNT * 95).div_ceil(100) - 1]
}

fn snapshot_tree(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, directory: &Path, snapshot: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(directory).expect("owned fixture directory") {
            let entry = entry.expect("owned entry");
            let path = entry.path();
            let kind = entry.file_type().expect("owned entry type");
            assert!(
                !kind.is_symlink(),
                "fixture snapshot must not follow redirected entries"
            );
            let relative = path
                .strip_prefix(root)
                .expect("inside exact owned root")
                .to_path_buf();
            if kind.is_dir() {
                snapshot.insert(relative, None);
                visit(root, &path, snapshot);
            } else {
                assert!(kind.is_file(), "plain fixture files only");
                snapshot.insert(relative, Some(fs::read(path).expect("fixture bytes")));
            }
        }
    }
    let mut snapshot = BTreeMap::new();
    visit(root, root, &mut snapshot);
    snapshot
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-native-diff-performance-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("new exclusively owned fixture");
        Self { path }
    }
    fn cleanup(&self) {
        fs::remove_dir_all(&self.path).expect("remove exact owned fixture");
        assert!(!self.path.exists(), "fixture cleanup readback");
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        if self.path.exists() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
