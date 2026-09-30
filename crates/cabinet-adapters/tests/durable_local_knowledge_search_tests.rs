use cabinet_adapters::durable_local_search_index::DurableLocalSearchIndex;
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::{DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    knowledge_search::{
        KnowledgeSearchCursor, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
        KnowledgeSourceKind,
    },
    search_index::{SearchDocumentRecord, SearchIndex},
};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn local_projection_returns_opaque_current_results_and_revision_bound_cursor() {
    let temp = Temp::new("safe-page");
    let workspace = workspace("workspace-1");
    let mut index = build(&temp);
    index
        .upsert_document(
            &workspace,
            record(
                "doc-1",
                "Architecture",
                "private/architecture.md",
                "cabinet needle",
            ),
        )
        .unwrap();
    index
        .upsert_document(
            &workspace,
            record("doc-2", "Roadmap", "private/roadmap.md", "cabinet next"),
        )
        .unwrap();

    let first = index
        .search_current(&context("workspace-1"), query("cabinet", 1, None))
        .unwrap();
    assert_eq!(first.results().len(), 1);
    let result = &first.results()[0];
    assert!(result.resource().as_str().starts_with("resource:v1:"));
    assert!(result.citation().as_str().starts_with("citation:v1:"));
    assert!(
        result
            .source_revision()
            .as_str()
            .starts_with("source-revision:v1:")
    );
    let rendered = format!("{result:?}");
    assert!(!rendered.contains("doc-1"));
    assert!(!rendered.contains("private/architecture.md"));

    let cursor = first.next_cursor().cloned().expect("second page");
    let second = index
        .search_current(&context("workspace-1"), query("cabinet", 1, Some(cursor)))
        .unwrap();
    assert_eq!(second.results().len(), 1);
    assert_eq!(first.source_revision(), second.source_revision());
}

#[test]
fn local_projection_uses_the_trusted_workspace_not_a_caller_supplied_locator() {
    let temp = Temp::new("workspace-guard");
    let workspace = workspace("workspace-1");
    let mut index = build(&temp);
    index
        .upsert_document(
            &workspace,
            record("doc-1", "Private", "private.md", "cabinet"),
        )
        .unwrap();

    let page = index
        .search_current(&context("workspace-2"), query("cabinet", 10, None))
        .expect("the other trusted workspace has its own empty projection");
    assert!(page.results().is_empty());
}

#[test]
fn local_projection_denies_a_context_without_search_scope() {
    let temp = Temp::new("scope-guard");
    let workspace = workspace("workspace-1");
    let mut index = build(&temp);
    index
        .upsert_document(
            &workspace,
            record("doc-1", "Private", "private.md", "cabinet"),
        )
        .unwrap();

    assert_eq!(
        index
            .search_current(
                &context_with_scopes("workspace-1", vec![ToolScope::Read]),
                query("cabinet", 10, None),
            )
            .expect_err("search scope is required before projection access"),
        KnowledgeSearchPortError::AccessDenied
    );
}

#[test]
fn local_projection_rejects_a_cursor_from_a_previous_revision() {
    let temp = Temp::new("revision-cursor");
    let workspace = workspace("workspace-1");
    let mut index = build(&temp);
    index
        .upsert_document(&workspace, record("doc-1", "One", "one.md", "cabinet"))
        .unwrap();
    index
        .upsert_document(&workspace, record("doc-2", "Two", "two.md", "cabinet"))
        .unwrap();
    let stale_cursor = index
        .search_current(&context("workspace-1"), query("cabinet", 1, None))
        .unwrap()
        .next_cursor()
        .cloned()
        .expect("cursor");
    index
        .upsert_document(&workspace, record("doc-3", "Three", "three.md", "cabinet"))
        .unwrap();

    assert_eq!(
        index
            .search_current(
                &context("workspace-1"),
                query("cabinet", 1, Some(stale_cursor))
            )
            .expect_err("old cursor must not mix projections"),
        KnowledgeSearchPortError::IndexStale
    );
}

fn build(temp: &Temp) -> DurableLocalSearchIndex {
    DurableLocalSearchIndex::new(temp.path.clone(), DocumentBodyPolicy::new(4096).unwrap())
}

fn record(id: &str, title: &str, path: &str, body: &str) -> SearchDocumentRecord {
    SearchDocumentRecord::new(
        DocumentId::new(id).unwrap(),
        DocumentTitle::new(title).unwrap(),
        DocumentPath::new(path).unwrap(),
        DocumentBody::new(body, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
    )
}

fn workspace(value: &str) -> WorkspaceId {
    WorkspaceId::new(value).unwrap()
}

fn context(workspace_id: &str) -> TrustedAccessContext {
    context_with_scopes(workspace_id, vec![ToolScope::Search])
}

fn context_with_scopes(workspace_id: &str, scopes: Vec<ToolScope>) -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        workspace(workspace_id),
        AccessAudience::new("desktop").unwrap(),
        scopes,
    )
    .unwrap()
}

fn query(text: &str, limit: usize, cursor: Option<KnowledgeSearchCursor>) -> KnowledgeSearchQuery {
    KnowledgeSearchQuery::new(text, vec![KnowledgeSourceKind::Document], limit, cursor).unwrap()
}

struct Temp {
    path: PathBuf,
}

impl Temp {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-local-knowledge-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
