use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopDocumentSearchRequestDto, DesktopDocumentSearchRuntime, DesktopLocalRestLifecycleCommand,
    DesktopLocalRestLifecycleStatus, DesktopPersonalLocalRestWorker, DesktopProjectionRuntime,
};
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::DocumentBodyPolicy,
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_platform::{
    fts5_search_index::Fts5SearchIndex, personal_local_knowledge_ports::PersonalLocalKnowledgePorts,
};
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessRecord,
    },
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
    local_bearer_credential::{
        LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerGenerator,
        LocalBearerSecret, PresentedLocalBearer,
    },
};
use cabinet_server::personal_local_rest_lifecycle_composition::PersonalLocalRestLifecycleEffects;

static NEXT_TEMP_ROOT: AtomicU64 = AtomicU64::new(0);

#[test]
fn desktop_owned_worker_serves_a_client_then_disables_the_actual_loopback_socket() {
    let temp = TempRoot::new();
    Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let ports = Arc::new(
        PersonalLocalKnowledgePorts::open(&temp.path, DocumentBodyPolicy::new(4096).unwrap())
            .unwrap(),
    );
    let worker = DesktopPersonalLocalRestWorker::spawn(
        context(),
        ports,
        PersonalLocalRestLifecycleEffects::new(Generator, Credentials::default()),
        AllowedRate,
        Audit,
    );

    let enabled = worker.execute(DesktopLocalRestLifecycleCommand::Enable);
    let endpoint = enabled.endpoint().expect("running endpoint").to_string();
    assert_eq!(enabled.state(), "running");
    let address = endpoint
        .strip_prefix("http://")
        .expect("scheme")
        .to_string();
    let client = thread::spawn(move || {
        let mut stream = TcpStream::connect(address).expect("connect");
        stream
            .write_all(
                format!(
                    "POST /api/v2/review/approve HTTP/1.1\r\nHost: 127.0.0.1:1\r\nAuthorization: Bearer {}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}",
                    "a".repeat(32)
                )
                .as_bytes(),
            )
            .expect("request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("response");
        response
    });
    assert!(client.join().expect("client").starts_with("HTTP/1.1 404"));

    assert_eq!(
        worker.execute(DesktopLocalRestLifecycleCommand::Disable),
        DesktopLocalRestLifecycleStatus::disabled()
    );
    assert!(TcpStream::connect(endpoint.strip_prefix("http://").unwrap()).is_err());
}

#[test]
fn worker_returns_a_bearer_only_from_the_explicit_enable_result() {
    let temp = TempRoot::new();
    Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let worker = DesktopPersonalLocalRestWorker::spawn(
        context(),
        Arc::new(
            PersonalLocalKnowledgePorts::open(&temp.path, DocumentBodyPolicy::new(4096).unwrap())
                .unwrap(),
        ),
        PersonalLocalRestLifecycleEffects::new(Generator, Credentials::default()),
        AllowedRate,
        Audit,
    );

    assert_eq!(worker.status(), DesktopLocalRestLifecycleStatus::disabled());
    let enabled = worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Enable);
    assert_eq!(enabled.status().state(), "running");
    assert_eq!(
        enabled
            .reveal()
            .expect("explicit enable reveal")
            .expose_for_explicit_copy(),
        "a".repeat(32)
    );
    assert!(worker.status().error().is_none());
    assert!(worker
        .execute_with_reveal(DesktopLocalRestLifecycleCommand::Disable)
        .reveal()
        .is_none());
}

#[test]
fn desktop_and_rest_search_return_the_same_current_document_candidates() {
    let temp = TempRoot::new();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "parity-document-1".into(),
                path: "notes/parity-document.md".into(),
                body: "# Parity Candidate\nshared-search-parity-token".into(),
                version_id: "parity-version-1".into(),
                snapshot_ref: "parity-snapshot-1".into(),
                author: "local-user".into(),
                summary: "Created".into(),
            })
            .ok
    );
    drop(authoring);

    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert!(projection.run_once().ok);
    let desktop_results = DesktopDocumentSearchRuntime::new(temp.path.clone(), policy)
        .unwrap()
        .execute(DesktopDocumentSearchRequestDto {
            workspace_id: "workspace-1".into(),
            text: "shared-search-parity-token".into(),
            limit: 20,
        })
        .data
        .expect("desktop search data")
        .results;

    let ports = Arc::new(PersonalLocalKnowledgePorts::open(&temp.path, policy).unwrap());
    let worker = DesktopPersonalLocalRestWorker::spawn(
        context(),
        ports,
        PersonalLocalRestLifecycleEffects::new(Generator, Credentials::default()),
        AllowedRate,
        Audit,
    );
    let enabled = worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Enable);
    let endpoint = enabled.status().endpoint().unwrap();
    let bearer = enabled
        .reveal()
        .expect("explicit enable reveal")
        .expose_for_explicit_copy();
    let rest_response = send_search_request(endpoint, bearer);
    let status_and_body = rest_response.split_once("\r\n\r\n").expect("HTTP body");
    assert!(status_and_body.0.starts_with("HTTP/1.1 200"));
    let rest_page: serde_json::Value = serde_json::from_str(status_and_body.1).unwrap();
    let rest_items = rest_page["items"].as_array().expect("REST search items");
    let rest_titles = rest_items
        .iter()
        .map(|item| item["title"].as_str().expect("safe title"))
        .collect::<Vec<_>>();
    let desktop_titles = desktop_results
        .iter()
        .map(|item| item.title.as_str())
        .collect::<Vec<_>>();

    assert_eq!(rest_titles, desktop_titles);
    assert_eq!(desktop_titles, ["Parity Candidate"]);
    assert!(!status_and_body.1.contains("parity-document-1"));
    assert!(!status_and_body.1.contains("notes/parity-document.md"));
    assert_eq!(
        worker.execute(DesktopLocalRestLifecycleCommand::Disable).state(),
        "disabled"
    );
}

#[test]
fn worker_shutdown_on_app_quit_closes_the_socket_and_a_restart_starts_disabled() {
    let temp = TempRoot::new();
    Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let ports = Arc::new(
        PersonalLocalKnowledgePorts::open(&temp.path, DocumentBodyPolicy::new(4096).unwrap())
            .unwrap(),
    );
    let endpoint = {
        let worker = DesktopPersonalLocalRestWorker::spawn(
            context(),
            Arc::clone(&ports),
            PersonalLocalRestLifecycleEffects::new(Generator, Credentials::default()),
            AllowedRate,
            Audit,
        );
        let enabled = worker.execute(DesktopLocalRestLifecycleCommand::Enable);
        assert_eq!(enabled.state(), "running");
        enabled.endpoint().expect("running endpoint").to_string()
    };

    assert!(TcpStream::connect(endpoint.strip_prefix("http://").unwrap()).is_err());
    let restarted = DesktopPersonalLocalRestWorker::spawn(
        context(),
        ports,
        PersonalLocalRestLifecycleEffects::new(Generator, Credentials::default()),
        AllowedRate,
        Audit,
    );
    assert_eq!(restarted.status(), DesktopLocalRestLifecycleStatus::disabled());
}

#[test]
fn worker_rotation_revokes_the_previous_bearer_without_changing_the_endpoint() {
    let temp = TempRoot::new();
    Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let worker = DesktopPersonalLocalRestWorker::spawn(
        context(),
        Arc::new(
            PersonalLocalKnowledgePorts::open(&temp.path, DocumentBodyPolicy::new(4096).unwrap())
                .unwrap(),
        ),
        PersonalLocalRestLifecycleEffects::new(RotatingGenerator::default(), Credentials::default()),
        AllowedRate,
        Audit,
    );
    let enabled = worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Enable);
    let endpoint = enabled.status().endpoint().expect("enabled endpoint").to_string();
    let old_bearer = enabled
        .reveal()
        .expect("enable reveal")
        .expose_for_explicit_copy()
        .to_string();
    let rotated = worker.execute_with_reveal(DesktopLocalRestLifecycleCommand::Rotate);
    assert_eq!(rotated.status().endpoint(), Some(endpoint.as_str()));
    let new_bearer = rotated
        .reveal()
        .expect("rotate reveal")
        .expose_for_explicit_copy()
        .to_string();

    assert!(send_guarded_request(&endpoint, &old_bearer).starts_with("HTTP/1.1 401"));
    assert!(send_guarded_request(&endpoint, &new_bearer).starts_with("HTTP/1.1 200"));
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("cabinet-server").unwrap(),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .unwrap()
}

struct Generator;
impl LocalBearerGenerator for Generator {
    fn generate(&mut self) -> Result<LocalBearerSecret, LocalBearerCredentialPortError> {
        LocalBearerSecret::new(&"a".repeat(32))
            .map_err(|_| LocalBearerCredentialPortError::Unavailable)
    }
}

#[derive(Default)]
struct RotatingGenerator(u8);
impl LocalBearerGenerator for RotatingGenerator {
    fn generate(&mut self) -> Result<LocalBearerSecret, LocalBearerCredentialPortError> {
        self.0 = self.0.saturating_add(1);
        let character = if self.0 == 1 { "a" } else { "b" };
        LocalBearerSecret::new(&character.repeat(32))
            .map_err(|_| LocalBearerCredentialPortError::Unavailable)
    }
}

#[derive(Default)]
struct Credentials(Option<LocalBearerSecret>);
impl LocalBearerCredentialStore for Credentials {
    fn replace(&mut self, secret: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        self.0 = Some(secret);
        Ok(())
    }
    fn matches(
        &self,
        presented: &PresentedLocalBearer,
    ) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(self.0.as_ref().is_some_and(|secret| {
            secret.expose_for_secure_boundary() == presented.expose_for_secure_boundary()
        }))
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        self.0 = None;
        Ok(())
    }
}

struct AllowedRate;
impl KnowledgeAccessRateLimitPort for AllowedRate {
    fn check_knowledge_access_rate_limit(
        &self,
        _: &KnowledgeAccessRateLimitKey,
        _: cabinet_ports::knowledge_access_audit::KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        Ok(KnowledgeAccessRateLimitDecision::Allowed)
    }
}

struct Audit;
impl KnowledgeAccessAuditPort for Audit {
    fn append_knowledge_access(
        &mut self,
        _: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        Ok(())
    }
}

fn send_guarded_request(endpoint: &str, bearer: &str) -> String {
    let address = endpoint.strip_prefix("http://").expect("scheme");
    let mut stream = TcpStream::connect(address).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("read timeout");
    stream
        .write_all(
            format!(
                "GET /api/v2/knowledge/recent HTTP/1.1\r\nHost: {address}\r\nAuthorization: Bearer {bearer}\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .expect("request");
    let mut response = String::new();
    match stream.read_to_string(&mut response) {
        Ok(_) => {}
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) && !response.is_empty() => {}
        Err(error) => panic!("response: {error}"),
    }
    response
}

fn send_search_request(endpoint: &str, bearer: &str) -> String {
    let address = endpoint.strip_prefix("http://").expect("scheme");
    let body = r#"{"text":"shared-search-parity-token","sources":["document"],"limit":20}"#;
    let mut stream = TcpStream::connect(address).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("read timeout");
    stream
        .write_all(
            format!(
                "POST /api/v2/knowledge/search HTTP/1.1\r\nHost: {address}\r\nAuthorization: Bearer {bearer}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .as_bytes(),
        )
        .expect("request");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("response");
    response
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
        let sequence = NEXT_TEMP_ROOT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cabinet-rest-worker-{}-{nonce}-{sequence}",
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
