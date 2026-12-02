use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryResponse, DesktopDocumentQueryRuntime,
    DesktopProjectionRuntime, DesktopV2KnowledgeAccessRuntime, DesktopV2KnowledgeRelatedRequestDto,
    DesktopV2KnowledgeSearchRequestDto, DesktopV2KnowledgeSearchRuntime,
};
use cabinet_domain::document::DocumentBodyPolicy;
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use std::{
    collections::{BTreeSet, HashSet},
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const NEIGHBORS_PER_DIRECTION: usize = 10;
const DOCUMENT_COUNT: usize = 21;
const RELATION_COUNT: usize = 20;
const MAX_BODY_BYTES: usize = 4096;
const WARMUP_COUNT: usize = 20;
const SAMPLE_COUNT: usize = 200;
const P95_BUDGET: Duration = Duration::from_millis(300);

#[test]
fn related_measurement_selects_the_190th_of_200_samples() {
    let samples = (0..SAMPLE_COUNT)
        .rev()
        .map(|n| Duration::from_nanos(n as u64))
        .collect();
    assert_eq!(p95(samples), Duration::from_nanos(189));
}

#[test]
#[ignore = "release-only Native durable outgoing/incoming link p95 acceptance evidence"]
fn native_current_link_and_backlink_query_meets_release_p95() {
    assert!(
        !cfg!(debug_assertions),
        "acceptance requires a release build"
    );
    let root = TempRoot::new();
    let writer = DesktopDocumentAuthoringRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("authoring runtime");
    let mut documents = Vec::new();
    let mut expected = BTreeSet::new();
    let mut center_body = "# Relation center\nlink-related-performance-needle\n".to_string();
    for ordinal in 1..=NEIGHBORS_PER_DIRECTION {
        let title = format!("Outgoing {ordinal:02}");
        let id = format!("link-out-{ordinal:02}");
        let body = format!("# {title}\nSynthetic outgoing target\n");
        seed_document(&writer, &id, &body);
        documents.push((id.clone(), body, format!("{id}-v1")));
        center_body.push_str(&format!("[[{title}]]\n"));
        expected.insert((title, "outgoing_link".to_string()));

        let title = format!("Incoming {ordinal:02}");
        let id = format!("link-in-{ordinal:02}");
        let body = format!("# {title}\n[[Relation center]]\n");
        seed_document(&writer, &id, &body);
        documents.push((id.clone(), body, format!("{id}-v1")));
        expected.insert((title, "incoming_link".to_string()));
    }
    seed_document(&writer, "link-center", &center_body);
    documents.push((
        "link-center".to_string(),
        center_body,
        "link-center-v1".to_string(),
    ));
    assert_eq!(documents.len(), DOCUMENT_COUNT);
    assert_eq!(expected.len(), RELATION_COUNT);
    drop(writer);
    let projection = DesktopProjectionRuntime::new(root.path.clone(), MAX_BODY_BYTES, 100, 3)
        .expect("projection runtime");
    let published = projection.run_once();
    assert!(published.ok, "fixture projection failed");
    assert_eq!(published.failed_count, 0);
    assert_eq!(published.retry_scheduled_count, 0);
    assert!(
        published.ready_count >= DOCUMENT_COUNT,
        "all fixture documents must publish"
    );
    drop(projection);

    let policy = DocumentBodyPolicy::new(MAX_BODY_BYTES).expect("body policy");
    let ports =
        Arc::new(PersonalLocalKnowledgePorts::open(&root.path, policy).expect("durable ports"));
    let search = DesktopV2KnowledgeSearchRuntime::with_ports(
        ports.clone(),
        "workspace-1",
        "desktop-local-user",
    )
    .expect("selected search runtime");
    let found = search.execute(DesktopV2KnowledgeSearchRequestDto {
        query: "link-related-performance-needle".into(),
        sources: vec!["document".into()],
        limit: 10,
        cursor: None,
    });
    assert!(found.ok, "fixture public resource lookup failed");
    let found = found.data.expect("search page");
    assert_eq!(found.items.len(), 1);
    assert_eq!(found.items[0].title, "Relation center");
    let resource = found.items[0].resource.clone();
    let access = DesktopV2KnowledgeAccessRuntime::with_ports(
        ports.clone(),
        "workspace-1",
        "desktop-local-user",
    )
    .expect("related runtime");
    let query =
        DesktopDocumentQueryRuntime::new(root.path.clone(), MAX_BODY_BYTES).expect("query runtime");
    let before = read_documents(&query, &documents);
    let mut samples = Vec::with_capacity(SAMPLE_COUNT);
    for ordinal in 0..(WARMUP_COUNT + SAMPLE_COUNT) {
        let started = Instant::now();
        let response = access.list_related(DesktopV2KnowledgeRelatedRequestDto {
            resource: resource.clone(),
            limit: RELATION_COUNT,
        });
        let elapsed = started.elapsed();
        assert!(response.ok, "Native related query failed");
        let page = response.data.expect("related data");
        assert!(
            !page["sourceRevision"]
                .as_str()
                .expect("source revision")
                .trim()
                .is_empty()
        );
        let items = page["items"].as_array().expect("related items");
        assert_eq!(items.len(), RELATION_COUNT);
        let mut actual = BTreeSet::new();
        let mut resources = HashSet::new();
        for item in items {
            let title = item["title"].as_str().expect("related title");
            let kind = item["relationKind"].as_str().expect("relation kind");
            let target = item["resource"].as_str().expect("public resource");
            assert!(!target.trim().is_empty() && target != resource);
            assert!(resources.insert(target), "related resource must not repeat");
            assert!(actual.insert((title.to_string(), kind.to_string())));
        }
        assert!(
            actual == expected,
            "exact outgoing and incoming targets are required"
        );
        if ordinal >= WARMUP_COUNT {
            samples.push(elapsed);
        }
    }
    let latency = p95(samples);
    println!(
        "native_document_links build=release serial=true documents={DOCUMENT_COUNT} relations={RELATION_COUNT} outgoing=10 incoming=10 warmup={WARMUP_COUNT} samples={SAMPLE_COUNT} p95_ms={:.3} budget_ms=300",
        latency.as_secs_f64() * 1000.0
    );
    assert!(latency <= P95_BUDGET, "Native link p95 exceeded 300ms");
    assert!(
        read_documents(&query, &documents) == before,
        "related reads must preserve current/history"
    );
    drop(query);
    drop(access);
    drop(search);
    drop(ports);
    root.cleanup();
}

fn seed_document(writer: &DesktopDocumentAuthoringRuntime, id: &str, body: &str) {
    let response = writer.execute(DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".into(),
        document_id: id.to_string(),
        path: format!("notes/{id}.md"),
        body: body.to_string(),
        version_id: format!("{id}-v1"),
        snapshot_ref: format!("{id}-s1"),
        author: "local-user".into(),
        summary: "Created".into(),
    });
    assert!(response.ok, "durable fixture publication failed");
}

fn read_documents(
    query: &DesktopDocumentQueryRuntime,
    documents: &[(String, String, String)],
) -> Vec<(DesktopDocumentQueryResponse, DesktopDocumentQueryResponse)> {
    documents
        .iter()
        .map(|(id, body, version)| {
            let current = query.execute(DesktopDocumentQueryRequestDto::Current {
                workspace_id: "workspace-1".into(),
                document_id: id.clone(),
            });
            assert!(current.ok, "current readback failed");
            let data = current.data.as_ref().expect("current data");
            assert!(data.body.as_deref() == Some(body.as_str()));
            assert!(data.current_version_token.as_deref() == Some(version.as_str()));
            assert_eq!(data.revision_number, Some(1));
            let history = query.execute(DesktopDocumentQueryRequestDto::History {
                workspace_id: "workspace-1".into(),
                document_id: id.clone(),
                cursor: None,
                limit: 20,
            });
            assert!(history.ok, "history readback failed");
            let data = history.data.as_ref().expect("history data");
            assert_eq!(data.entries.len(), 1);
            assert!(data.entries[0].version_token == *version);
            assert!(!data.has_more && data.next_cursor.is_none());
            (current, history)
        })
        .collect()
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
            "cabinet-native-link-performance-{}-{nonce}",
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
