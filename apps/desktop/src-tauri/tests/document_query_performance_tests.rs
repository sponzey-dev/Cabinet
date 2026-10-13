use cabinet_adapters::local_version_store::VERSION_HISTORY_FILE;
use cabinet_desktop_shell::{
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryRuntime,
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const BODY_LINES: usize = 1024;
const VERSION_COUNT: usize = 32;
const PAGE_LIMIT: u16 = 20;
const WARMUP_COUNT: usize = 20;
const SAMPLE_COUNT: usize = 200;
const MAX_BODY_BYTES: usize = 64 * 1024;
const P95_BUDGET: Duration = Duration::from_millis(300);

#[test]
fn nearest_rank_p95_uses_the_190th_of_200_samples() {
    let samples = (0..SAMPLE_COUNT)
        .rev()
        .map(|n| Duration::from_nanos(n as u64))
        .collect();
    assert_eq!(p95(samples), Duration::from_nanos(189));
}

#[test]
#[ignore = "release-only Native durable current/history p95 acceptance evidence"]
fn native_current_and_bounded_history_queries_meet_release_p95() {
    assert!(
        !cfg!(debug_assertions),
        "acceptance requires a release build"
    );
    let root = TempRoot::new();
    let writer = DesktopDocumentMutationRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("mutation runtime");
    let mut current_version = String::new();
    let mut current_body = String::new();
    for revision in 1..=VERSION_COUNT {
        let body = standard_body(revision);
        assert_eq!(body.lines().count(), BODY_LINES);
        assert!(body.len() <= MAX_BODY_BYTES);
        let request = if revision == 1 {
            DesktopDocumentMutationRequestDto::Create {
                operation_id: "query-performance-create".into(),
                workspace_id: "workspace-1".into(),
                document_id: "query-performance-document".into(),
                body: body.clone(),
                author: "local-user".into(),
                summary: "Created".into(),
            }
        } else {
            DesktopDocumentMutationRequestDto::Update {
                operation_id: format!("query-performance-update-{revision}"),
                workspace_id: "workspace-1".into(),
                document_id: "query-performance-document".into(),
                expected_current_version_id: current_version.clone(),
                body: body.clone(),
                author: "local-user".into(),
                summary: "Updated".into(),
            }
        };
        let response = writer.execute(request);
        assert!(response.ok, "fixture publication failed");
        current_version = response.data.expect("mutation data").current_version_id;
        current_body = body;
    }
    drop(writer);

    let query = DesktopDocumentQueryRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("reopened query runtime");
    let mut current_samples = Vec::with_capacity(SAMPLE_COUNT);
    let mut history_samples = Vec::with_capacity(SAMPLE_COUNT);
    for ordinal in 0..(WARMUP_COUNT + SAMPLE_COUNT) {
        let started = Instant::now();
        let current = query.execute(current_request());
        let elapsed = started.elapsed();
        assert!(current.ok, "current query failed");
        let data = current.data.expect("current data");
        assert_eq!(data.kind, "current");
        assert_eq!(data.revision_number, Some(VERSION_COUNT as u64));
        assert!(data.current_version_token.as_deref() == Some(current_version.as_str()));
        assert!(data.body.as_deref() == Some(current_body.as_str()));
        assert_eq!(data.title.as_deref(), Some("Query performance 32"));
        if ordinal >= WARMUP_COUNT {
            current_samples.push(elapsed);
        }
    }
    for ordinal in 0..(WARMUP_COUNT + SAMPLE_COUNT) {
        let started = Instant::now();
        let history = query.execute(history_request());
        let elapsed = started.elapsed();
        assert!(history.ok, "history query failed");
        let data = history.data.expect("history data");
        assert_eq!(data.kind, "history");
        assert_eq!(data.entries.len(), usize::from(PAGE_LIMIT));
        assert!(data.has_more && data.next_cursor.is_some());
        for (offset, entry) in data.entries.iter().enumerate() {
            assert_eq!(entry.revision_number, (offset + 1) as u64);
        }
        if ordinal >= WARMUP_COUNT {
            history_samples.push(elapsed);
        }
    }
    for (target, samples) in [("current", current_samples), ("history", history_samples)] {
        let latency = p95(samples);
        println!(
            "native_document_query target={target} build=release serial=true documents=1 body_lines={BODY_LINES} versions={VERSION_COUNT} page_limit={PAGE_LIMIT} warmup={WARMUP_COUNT} samples={SAMPLE_COUNT} p95_ms={:.3} budget_ms=300",
            latency.as_secs_f64() * 1000.0
        );
        assert!(latency <= P95_BUDGET, "{target} p95 exceeded 300ms");
    }

    let first_page = query
        .execute(history_request())
        .data
        .expect("first history page");
    let last_page = query.execute(DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".into(),
        document_id: "query-performance-document".into(),
        cursor: first_page.next_cursor,
        limit: PAGE_LIMIT,
    });
    assert!(
        last_page.ok,
        "returned cursor must resume the next bounded page"
    );
    let last_page = last_page.data.expect("last history page");
    assert_eq!(
        last_page.entries.len(),
        VERSION_COUNT - usize::from(PAGE_LIMIT)
    );
    assert!(!last_page.has_more && last_page.next_cursor.is_none());
    for (offset, entry) in last_page.entries.iter().enumerate() {
        assert_eq!(
            entry.revision_number,
            (usize::from(PAGE_LIMIT) + offset + 1) as u64
        );
    }

    // A broken history index must affect history, not a direct current revision read.
    let mut history_files = Vec::new();
    collect_history_files(&root.path.join("document-versions"), &mut history_files);
    assert_eq!(history_files.len(), 1, "exactly one owned document history");
    fs::write(&history_files[0], "invalid history token !\n").expect("owned corruption fixture");
    let current = query.execute(current_request());
    assert!(current.ok, "current must not read the history index");
    assert!(current.data.expect("current data").body.as_deref() == Some(current_body.as_str()));
    let history = query.execute(history_request());
    assert!(
        !history.ok && history.data.is_none(),
        "history corruption must fail closed"
    );
    drop(query);
    root.cleanup();
}

fn current_request() -> DesktopDocumentQueryRequestDto {
    DesktopDocumentQueryRequestDto::Current {
        workspace_id: "workspace-1".into(),
        document_id: "query-performance-document".into(),
    }
}

fn history_request() -> DesktopDocumentQueryRequestDto {
    DesktopDocumentQueryRequestDto::History {
        workspace_id: "workspace-1".into(),
        document_id: "query-performance-document".into(),
        cursor: None,
        limit: PAGE_LIMIT,
    }
}

fn standard_body(revision: usize) -> String {
    let mut body = format!("# Query performance {revision}\n");
    for line in 1..BODY_LINES {
        body.push_str(&format!("{line:04} 한글 Unicode🙂\n"));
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

fn collect_history_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("owned version fixture") {
        let entry = entry.expect("owned entry");
        let kind = entry.file_type().expect("owned entry type");
        assert!(
            !kind.is_symlink(),
            "fixture must not follow a redirected entry"
        );
        if kind.is_dir() {
            collect_history_files(&entry.path(), files);
        } else if entry.file_name() == VERSION_HISTORY_FILE {
            files.push(entry.path());
        }
    }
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
            "cabinet-native-query-performance-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create a new exclusively owned fixture");
        Self { path }
    }

    fn cleanup(&self) {
        fs::remove_dir_all(&self.path).expect("remove exact owned test fixture");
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
