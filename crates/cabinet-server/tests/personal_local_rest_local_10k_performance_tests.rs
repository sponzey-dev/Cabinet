use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use cabinet_adapters::{
    durable_knowledge_access_audit::DurableKnowledgeAccessAudit,
    in_memory_knowledge_access_rate_limit::{
        InMemoryKnowledgeAccessRateLimit, KnowledgeAccessRateLimitClock,
        KnowledgeAccessRateLimitPolicy,
    },
    local_document_repository::LocalDocumentRepository,
};
use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    tool::ToolScope,
    user::UserId,
    version::CurrentDocumentSnapshot,
    workspace::WorkspaceId,
};
use cabinet_platform::{
    fts5_search_index::Fts5SearchIndex, personal_local_knowledge_ports::PersonalLocalKnowledgePorts,
};
use cabinet_ports::{
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    local_bearer_credential::{
        LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerSecret,
        PresentedLocalBearer,
    },
    search_index::SearchDocumentRecord,
};
use cabinet_server::{
    personal_local_rest_executor::PersonalLocalRestKnowledgePorts,
    personal_local_rest_http_runtime::PersonalLocalRestHttpRuntime,
    personal_local_rest_loopback_listener::PersonalLocalRestLoopbackListener,
};

const DOCUMENT_COUNT: usize = 10_000;
const WARM_UP_SAMPLES: usize = 20;
const SAMPLES: usize = 200;
const P95_BUDGET_MS: u128 = 300;
const FIXTURE_FINGERPRINT: &str = "personal-local-rest-current-10k-v1";

/// Release-only REST evidence: actual loopback HTTP plus current durable search/read ports.
#[test]
#[ignore = "release-only personal-local REST current read/search latency acceptance evidence"]
fn local_10k_current_rest_read_search_paths_meet_the_300ms_p95_goal() {
    assert!(!cfg!(debug_assertions), "acceptance requires release mode");
    let root = TempRoot::new();
    let fixture = seed(root.path());
    let ports = PersonalLocalKnowledgePorts::open(root.path(), body_policy()).expect("open ports");
    let rate_limit = InMemoryKnowledgeAccessRateLimit::new(
        KnowledgeAccessRateLimitPolicy::new(((WARM_UP_SAMPLES + SAMPLES) * 2 + 1) as u16, 60, 8)
            .expect("rate policy"),
        FixedRateLimitClock,
    );
    let mut audit = DurableKnowledgeAccessAudit::new(root.path().to_path_buf());

    for request in fixture.requests() {
        let p95 = measure_p95(&ports, &rate_limit, &mut audit, &request);
        let p95_ms = p95.as_secs_f64() * 1_000.0;
        println!(
            "personal_local_rest_local_10k_p95_ms fixture_fingerprint={FIXTURE_FINGERPRINT} fixture_documents={DOCUMENT_COUNT} warm_up={WARM_UP_SAMPLES} samples={SAMPLES} operation={} p95_ms={p95_ms:.3} resolution=nanosecond",
            request.operation,
        );
        assert!(
            p95 <= Duration::from_millis(P95_BUDGET_MS as u64),
            "{} p95={p95_ms:.3}ms exceeds {P95_BUDGET_MS}ms",
            request.operation,
        );
    }
    drop(audit);
    drop(ports);
    fs::remove_dir_all(root.path()).expect("cleanup owned REST fixture");
    assert!(!root.path().exists());
}

fn measure_p95(
    ports: &PersonalLocalKnowledgePorts,
    rate_limit: &InMemoryKnowledgeAccessRateLimit<FixedRateLimitClock>,
    audit: &mut DurableKnowledgeAccessAudit,
    request: &RestRequest,
) -> Duration {
    for _ in 0..WARM_UP_SAMPLES {
        assert_success(ports, rate_limit, audit, request);
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let started = Instant::now();
        assert_success(ports, rate_limit, audit, request);
        samples.push(started.elapsed());
    }
    samples.sort_unstable();
    samples[(SAMPLES * 95).div_ceil(100) - 1]
}

fn assert_success(
    ports: &PersonalLocalKnowledgePorts,
    rate_limit: &InMemoryKnowledgeAccessRateLimit<FixedRateLimitClock>,
    audit: &mut DurableKnowledgeAccessAudit,
    request: &RestRequest,
) {
    let listener = PersonalLocalRestLoopbackListener::bind().expect("loopback bind");
    let address = listener
        .endpoint()
        .as_str()
        .strip_prefix("http://")
        .expect("scheme")
        .to_owned();
    let host = address.clone();
    let request_line = request.http_request(&host);
    let client = thread::spawn(move || {
        let mut stream = TcpStream::connect(address).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .expect("read timeout");
        stream.write_all(request_line.as_bytes()).expect("request");
        read_complete_http_response(&mut stream)
    });
    PersonalLocalRestHttpRuntime::new(
        &listener,
        context(),
        &Credentials,
        rate_limit,
        audit,
        PersonalLocalRestKnowledgePorts::new(ports, ports, ports, ports).with_asset_metadata(ports),
    )
    .serve_one()
    .expect("serve one");
    let response = client.join().expect("client");
    assert!(response.starts_with("HTTP/1.1 200"));
    assert!(response_is_complete(response.as_bytes()), "complete HTTP response");
    let (_, body) = response.split_once("\r\n\r\n").expect("HTTP body");
    let value: serde_json::Value = serde_json::from_str(body).expect("JSON body");
    assert!(value["error"].is_null(), "success must not contain an error");
    assert!(!value["source_revision"].as_str().expect("source revision").is_empty());
    match request.operation {
        "search" => {
            let items = value["items"].as_array().expect("search items");
            assert_eq!(items.len(), 20, "populated bounded search page");
            assert!(!value["next_cursor"].as_str().expect("continuation").is_empty());
            let mut resources = std::collections::HashSet::new();
            for item in items {
                let resource = item["resource"].as_str().expect("resource");
                assert!(resource.starts_with("cabinet://knowledge/v2/document/"));
                assert!(resources.insert(resource), "unique search result");
                assert_eq!(item["source"], "document");
                assert!(item["title"].as_str().expect("title").starts_with("Benchmark "));
                assert!(!item["citation"].as_str().expect("citation").is_empty());
                assert!(!item["source_revision"].as_str().expect("item revision").is_empty());
            }
        }
        "read" => {
            let request_body: serde_json::Value = serde_json::from_str(&request.body).unwrap();
            assert_eq!(value["resource"], request_body["uri"]);
            assert_eq!(value["title"], "Benchmark 09999");
            assert_eq!(value["markdown"], "benchmark indexed content 09999");
        }
        _ => panic!("unexpected measured operation"),
    }
}

fn read_complete_http_response(stream: &mut TcpStream) -> String {
    let mut response = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).expect("response");
        if read == 0 || response_is_complete(&response) {
            break;
        }
        response.extend_from_slice(&chunk[..read]);
        if response_is_complete(&response) {
            break;
        }
    }
    String::from_utf8(response).expect("HTTP response UTF-8")
}

fn response_is_complete(response: &[u8]) -> bool {
    let Some(header_end) = response.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let Ok(headers) = std::str::from_utf8(&response[..header_end]) else {
        return false;
    };
    let content_length = headers
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .and_then(|value| value.parse::<usize>().ok());
    content_length.is_some_and(|length| response.len() >= header_end + 4 + length)
}

struct Fixture {
    document_uri: String,
}
impl Fixture {
    fn requests(&self) -> [RestRequest; 2] {
        [
            RestRequest::post(
                "search",
                "/api/v2/knowledge/search",
                r#"{"text":"benchmark","sources":["document"],"limit":20}"#,
            ),
            RestRequest::post(
                "read",
                "/api/v2/knowledge/documents/read",
                format!(r#"{{"uri":"{}"}}"#, self.document_uri),
            ),
        ]
    }
}

struct RestRequest {
    operation: &'static str,
    path: &'static str,
    body: String,
}
impl RestRequest {
    fn post(operation: &'static str, path: &'static str, body: impl Into<String>) -> Self {
        Self {
            operation,
            path,
            body: body.into(),
        }
    }
    fn http_request(&self, host: &str) -> String {
        format!(
            "POST {} HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.path,
            "a".repeat(32),
            self.body.len(),
            self.body
        )
    }
}

fn seed(root: &Path) -> Fixture {
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let policy = body_policy();
    let mut documents =
        LocalDocumentRepository::with_body_policy(root.join("authoring-current"), policy);
    let mut search =
        Fts5SearchIndex::open(&root.join("search-projection.sqlite")).expect("search index");
    let mut records = Vec::with_capacity(DOCUMENT_COUNT);
    for index in 0..DOCUMENT_COUNT {
        let id = DocumentId::new(&format!("doc-{index:05}")).expect("document");
        let title = DocumentTitle::new(&format!("Benchmark {index:05}")).expect("title");
        let path = DocumentPath::new(&format!("fixture/{index:05}.md")).expect("path");
        let body = DocumentBody::new(&format!("benchmark indexed content {index:05}"), policy)
            .expect("body");
        documents
            .put_current(
                &workspace,
                CurrentDocumentRecord::new(
                    DocumentMetadata::new(id.clone(), title.clone(), path.clone())
                        .expect("metadata"),
                    CurrentDocumentSnapshot::new(id.clone(), body.clone()),
                )
                .expect("current"),
            )
            .expect("put");
        records.push(SearchDocumentRecord::new(id, title, path, body));
    }
    search
        .upsert_documents(&workspace, &records)
        .expect("index records");
    let handle = search
        .resource_for_document(&workspace, &DocumentId::new("doc-09999").expect("document"))
        .expect("resource")
        .expect("current resource");
    Fixture {
        document_uri: V2PublicResourceUri::from_handle(V2PublicResourceKind::Document, &handle)
            .as_str()
            .to_owned(),
    }
}

fn body_policy() -> DocumentBodyPolicy {
    DocumentBodyPolicy::new(4096).expect("policy")
}
fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("desktop-local-user").expect("user"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .expect("context")
}
struct Credentials;
impl LocalBearerCredentialStore for Credentials {
    fn replace(&mut self, _: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
    fn matches(&self, _: &PresentedLocalBearer) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(true)
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        Ok(())
    }
}
struct FixedRateLimitClock;
impl KnowledgeAccessRateLimitClock for FixedRateLimitClock {
    fn now_seconds(&self) -> u64 {
        1
    }
}
struct TempRoot(PathBuf);
impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-personal-local-rest-10k-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self(path)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
