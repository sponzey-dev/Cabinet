use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentSearchRequestDto, DesktopDocumentSearchRuntime, DesktopProjectionRuntime,
};
use cabinet_domain::document::DocumentBodyPolicy;
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const WARM_UP_SAMPLES: usize = 20;
const MEASURED_SAMPLES: usize = 200;
const P95_BUDGET: Duration = Duration::from_secs(1);

/// Measures canonical durable authoring commit through projection publication to a visible
/// desktop-search result. This is deliberately separate from engine-only candidate benchmarks.
#[test]
#[ignore = "release-only current-source durable commit-to-search freshness evidence"]
fn durable_document_commit_to_search_freshness_stays_within_one_second_p95() {
    let temp = TempRoot::new();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(authoring
        .execute(DesktopDocumentAuthoringRequestDto::Create {
            workspace_id: "workspace-1".into(),
            document_id: "freshness-document".into(),
            path: "notes/freshness.md".into(),
            body: "# Freshness\ninitial-index-token".into(),
            version_id: "freshness-v0".into(),
            snapshot_ref: "freshness-s0".into(),
            author: "local-user".into(),
            summary: "Created".into(),
        })
        .ok);
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    let initial = projection.run_once();
    assert!(initial.ok, "initial projection={initial:?}");
    assert_eq!(initial.failed_count, 0);

    let search = DesktopDocumentSearchRuntime::new(temp.path.clone(), policy).unwrap();
    let mut current_version = "freshness-v0".to_string();
    let mut samples = Vec::with_capacity(MEASURED_SAMPLES);
    for ordinal in 0..(WARM_UP_SAMPLES + MEASURED_SAMPLES) {
        let next_version = format!("freshness-v{}", ordinal + 1);
        let snapshot_ref = format!("freshness-s{}", ordinal + 1);
        let token = format!("freshness-query-token-{ordinal:03}");
        let started = Instant::now();
        let committed = authoring.execute(DesktopDocumentAuthoringRequestDto::Update {
            workspace_id: "workspace-1".into(),
            document_id: "freshness-document".into(),
            body: format!("# Freshness\n{token}"),
            expected_version_id: current_version.clone(),
            version_id: next_version.clone(),
            snapshot_ref,
            author: "local-user".into(),
            summary: "Updated".into(),
        });
        assert!(committed.ok, "update={committed:?}");

        let published = projection.run_once();
        assert!(published.ok, "projection={published:?}");
        assert_eq!(published.failed_count, 0);

        let result = search.execute(DesktopDocumentSearchRequestDto {
            workspace_id: "workspace-1".into(),
            text: token,
            limit: 10,
        });
        assert!(result.ok, "search={result:?}");
        let results = result.data.expect("search data").results;
        assert_eq!(results.len(), 1, "latest committed revision was not searchable");
        assert_eq!(results[0].document_id, "freshness-document");

        current_version = next_version;
        if ordinal >= WARM_UP_SAMPLES {
            samples.push(started.elapsed());
        }
    }

    samples.sort_unstable();
    let p95 = samples[(samples.len() * 95).div_ceil(100) - 1];
    println!(
        "current_source_commit_to_search_p95_ms fixture_documents=1 warm_up={WARM_UP_SAMPLES} samples={MEASURED_SAMPLES} p95_ms={:.3} budget_ms={}",
        p95.as_secs_f64() * 1_000.0,
        P95_BUDGET.as_millis()
    );
    assert!(p95 <= P95_BUDGET, "commit-to-search p95={p95:?}");
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-search-freshness-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
