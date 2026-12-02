use cabinet_adapters::{
    durable_local_link_index::DurableLocalLinkIndex,
    durable_recent_changes_projection::DurableRecentChangesProjection,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_domain::{
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    link::{Backlink, SourceRange},
    projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity},
    version::{CurrentDocumentSnapshot, VersionId},
    workspace::WorkspaceId,
};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::{
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    knowledge_recent_changes_projection::KnowledgeRecentChangesProjectionPort,
    link_index::{LinkIndex, LinkProjectionRecord},
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn mcp_stdio_process_bootstraps_without_legacy_stdout_or_configuration() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cabinet-server"))
        .arg("--mcp-stdio")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn MCP process");
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"client\",\"version\":\"1\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n",
    );
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write input");

    let output = child.wait_with_output().expect("process output");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let lines = std::str::from_utf8(&output.stdout)
        .expect("utf8")
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("JSON-RPC"))
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["id"], 1);
    assert_eq!(lines[1]["id"], 2);
}

#[test]
fn mcp_stdio_process_uses_an_explicit_personal_local_root_for_tool_calls() {
    let root = TestRoot::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cabinet-server"))
        .args(["--mcp-stdio", "--app-data-root"])
        .arg(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn MCP process");
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"client\",\"version\":\"1\"}}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"cabinet.search_knowledge\",\"arguments\":{\"text\":\"cabinet\",\"sources\":[\"document\"]}}}\n",
    );
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write input");

    let output = child.wait_with_output().expect("process output");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let lines = std::str::from_utf8(&output.stdout)
        .expect("utf8")
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("JSON-RPC"))
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1]["id"], 2);
    assert_eq!(
        lines[1]["result"]["structuredContent"]["items"],
        serde_json::json!([])
    );
    assert!(
        !std::str::from_utf8(&output.stdout)
            .unwrap()
            .contains(root.path().to_str().unwrap())
    );
    let audit_directory = root.path().join("knowledge-access-audit");
    let audit_paths = fs::read_dir(&audit_directory)
        .expect("content-free audit directory")
        .map(|entry| entry.expect("audit entry").path())
        .collect::<Vec<_>>();
    assert_eq!(audit_paths.len(), 1);
    let audit = fs::read_to_string(&audit_paths[0]).expect("audit fact");
    assert!(audit.contains("operation\tsearch"));
    assert!(audit.contains("outcome\tallowed"));
    assert!(!audit.contains("cabinet"));
    assert!(!audit.contains(root.path().to_str().unwrap()));
}

#[test]
fn rejects_invalid_personal_local_root_without_echoing_it() {
    let invalid_root = "relative-private-root";
    let output = Command::new(env!("CARGO_BIN_EXE_cabinet-server"))
        .args(["--mcp-stdio", "--app-data-root", invalid_root])
        .output()
        .expect("run MCP process");

    assert_eq!(output.status.code(), Some(5));
    assert!(output.stdout.is_empty());
    let stderr = std::str::from_utf8(&output.stderr).unwrap();
    assert!(stderr.contains("product_log_event=mcp_stdio.configuration_failed"));
    assert!(stderr.contains("error_code=MCP_STDIO_CONFIGURATION_INVALID"));
    assert!(!stderr.contains(invalid_root));
}

#[test]
fn mcp_stdio_process_reads_document_relations_and_recent_changes_from_one_durable_local_root() {
    let root = TestRoot::new();
    let document_uri = seed_current_knowledge(root.path());
    let mut child = Command::new(env!("CARGO_BIN_EXE_cabinet-server"))
        .args(["--mcp-stdio", "--app-data-root"])
        .arg(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn MCP process");
    let input = format!(
        concat!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{{}},\"clientInfo\":{{\"name\":\"client\",\"version\":\"1\"}}}}}}\n",
            "{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}}\n",
            "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"cabinet.read_document\",\"arguments\":{{\"uri\":\"{}\"}}}}}}\n",
            "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"cabinet.list_related\",\"arguments\":{{\"uri\":\"{}\",\"limit\":20}}}}}}\n",
            "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{{\"name\":\"cabinet.get_recent_changes\",\"arguments\":{{\"limit\":20}}}}}}\n"
        ),
        document_uri, document_uri
    );
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().expect("process output");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout).unwrap();
    let lines = text
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[1]["result"]["structuredContent"]["title"], "Cabinet");
    assert_eq!(
        lines[1]["result"]["content"][0]["resource"]["text"],
        "# Cabinet"
    );
    assert_eq!(
        lines[2]["result"]["structuredContent"]["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        lines[3]["result"]["structuredContent"]["items"][0]["summary"],
        "Cabinet"
    );
    assert!(!text.contains(root.path().to_str().unwrap()));
    assert!(!text.contains("authoring-current"));
    assert!(!text.contains("resource:v1:"));
}

fn seed_current_knowledge(root: &std::path::Path) -> String {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let source = DocumentId::new("source").unwrap();
    let related = DocumentId::new("related").unwrap();
    let body_policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut documents =
        LocalDocumentRepository::with_body_policy(root.join("authoring-current"), body_policy);
    for (id, title, body) in [
        (&source, "Cabinet", "# Cabinet"),
        (&related, "Related", "# Related"),
    ] {
        documents
            .put_current(
                &workspace,
                CurrentDocumentRecord::new(
                    DocumentMetadata::new(
                        id.clone(),
                        DocumentTitle::new(title).unwrap(),
                        DocumentPath::new(&format!("{}.md", id.as_str())).unwrap(),
                    )
                    .unwrap(),
                    CurrentDocumentSnapshot::new(
                        id.clone(),
                        DocumentBody::new(body, body_policy).unwrap(),
                    ),
                )
                .unwrap(),
            )
            .unwrap();
    }
    let mut search = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
    for (id, title, body) in [
        (&source, "Cabinet", "# Cabinet"),
        (&related, "Related", "# Related"),
    ] {
        search
            .upsert_document(
                &workspace,
                SearchDocumentRecord::new(
                    id.clone(),
                    DocumentTitle::new(title).unwrap(),
                    DocumentPath::new(&format!("{}.md", id.as_str())).unwrap(),
                    DocumentBody::new(body, body_policy).unwrap(),
                ),
            )
            .unwrap();
    }
    let resource = search
        .resource_for_document(&workspace, &source)
        .unwrap()
        .unwrap();
    let mut links = DurableLocalLinkIndex::new(root.to_path_buf());
    links
        .replace_document_links(
            &workspace,
            LinkProjectionRecord::new(
                source.clone(),
                vec![Backlink::new(
                    source.clone(),
                    related,
                    SourceRange::new(0, 1).unwrap(),
                )],
                vec![],
            )
            .unwrap(),
        )
        .unwrap();
    let mut changes = DurableRecentChangesProjection::new(root.to_path_buf());
    changes
        .replace_current_document_change(
            ProjectionWorkIdentity::for_change(
                workspace,
                source,
                VersionId::new("v1").unwrap(),
                ProjectionKind::Search,
                ProjectionChangeKind::Updated,
            )
            .with_occurred_at_epoch_ms(1_723_960_000_123)
            .unwrap(),
        )
        .unwrap();
    V2PublicResourceUri::from_handle(V2PublicResourceKind::Document, &resource)
        .as_str()
        .to_owned()
}

struct TestRoot(PathBuf);
impl TestRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-mcp-process-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}
impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
