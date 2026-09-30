use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchCursor, KnowledgeSearchError, KnowledgeSearchPage, KnowledgeSearchPort,
    KnowledgeSearchPortError, KnowledgeSearchQuery, KnowledgeSearchResult, KnowledgeSnippet,
    KnowledgeSourceKind, KnowledgeSourceRevision, MAX_KNOWLEDGE_SEARCH_LIMIT,
};
use std::cell::RefCell;

#[test]
fn knowledge_search_query_normalizes_requested_sources_and_preserves_opaque_cursor() {
    let query = KnowledgeSearchQuery::new(
        "  Cabinet SEARCH  ",
        vec![
            KnowledgeSourceKind::Document,
            KnowledgeSourceKind::AssetMetadata,
        ],
        20,
        Some(KnowledgeSearchCursor::new("search:v1:next_page_2").expect("cursor")),
    )
    .expect("query");

    assert_eq!(query.text(), "cabinet search");
    assert_eq!(
        query.source_kinds(),
        &[
            KnowledgeSourceKind::Document,
            KnowledgeSourceKind::AssetMetadata
        ]
    );
    assert_eq!(query.limit(), 20);
    assert_eq!(
        query.cursor().expect("cursor").as_str(),
        "search:v1:next_page_2"
    );
}

#[test]
fn knowledge_search_values_fail_closed_for_invalid_input() {
    assert_eq!(
        KnowledgeSourceKind::from_key("canvas").expect_err("unsupported source"),
        KnowledgeSearchError::UnsupportedSourceKind
    );
    assert_eq!(
        KnowledgeSearchCursor::new("docs/private.md").expect_err("non-opaque cursor"),
        KnowledgeSearchError::InvalidCursor
    );
    assert_eq!(
        KnowledgeSearchQuery::new("\n", vec![KnowledgeSourceKind::Document], 1, None)
            .expect_err("empty query"),
        KnowledgeSearchError::InvalidQuery
    );
    assert_eq!(
        KnowledgeSearchQuery::new("cabinet", vec![], MAX_KNOWLEDGE_SEARCH_LIMIT + 1, None,)
            .expect_err("invalid sources take precedence"),
        KnowledgeSearchError::EmptySourceKinds
    );
    assert_eq!(
        KnowledgeSearchQuery::new(
            "cabinet",
            vec![KnowledgeSourceKind::Document],
            MAX_KNOWLEDGE_SEARCH_LIMIT + 1,
            None,
        )
        .expect_err("invalid limit"),
        KnowledgeSearchError::InvalidLimit
    );
}

#[test]
fn knowledge_search_result_exposes_only_bounded_visible_values_and_opaque_references() {
    let result = KnowledgeSearchResult::new(
        KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
        KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
        KnowledgeSnippet::new("The current document describes the searchable contract.")
            .expect("snippet"),
        KnowledgeCitationAnchor::new("citation:v1:anchor_9").expect("citation"),
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
        KnowledgeSourceKind::Document,
    );

    assert_eq!(result.resource().as_str(), "resource:v1:document_42");
    assert_eq!(result.title().as_str(), "Cabinet Search Contract");
    assert_eq!(
        result.snippet().as_str(),
        "The current document describes the searchable contract."
    );
    assert_eq!(result.citation().as_str(), "citation:v1:anchor_9");
    assert_eq!(
        result.source_revision().as_str(),
        "source-revision:v1:projection_8"
    );
    assert_eq!(result.source_kind(), KnowledgeSourceKind::Document);
}

#[test]
fn knowledge_search_result_values_reject_storage_like_and_unbounded_references() {
    assert_eq!(
        KnowledgeResourceHandle::new("resource:v1:docs/private.md")
            .expect_err("storage path is not opaque"),
        KnowledgeSearchError::InvalidResourceHandle
    );
    assert_eq!(
        KnowledgeSourceRevision::new("version-42").expect_err("raw version is not public revision"),
        KnowledgeSearchError::InvalidSourceRevision
    );
    assert_eq!(
        KnowledgePresentationTitle::new("\u{0000}").expect_err("control title"),
        KnowledgeSearchError::InvalidPresentationTitle
    );
    assert_eq!(
        KnowledgeSnippet::new(&"a".repeat(601)).expect_err("unbounded snippet"),
        KnowledgeSearchError::InvalidSnippet
    );
}

#[test]
fn knowledge_search_port_receives_trusted_context_and_returns_current_revision_page() {
    let expected_context = trusted_context();
    let port = FakeKnowledgeSearchPort::new(
        KnowledgeSearchPage::new(
            vec![result("resource:v1:document_42")],
            KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            Some(KnowledgeSearchCursor::new("search:v1:page_2").expect("cursor")),
        )
        .expect("page"),
    );

    let page = port
        .search_current(
            &expected_context,
            KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 20, None)
                .expect("query"),
        )
        .expect("page");

    assert_eq!(port.seen_actor(), Some("actor-1".to_string()));
    assert_eq!(page.results().len(), 1);
    assert_eq!(
        page.source_revision().as_str(),
        "source-revision:v1:projection_8"
    );
    assert_eq!(
        page.next_cursor().expect("cursor").as_str(),
        "search:v1:page_2"
    );
}

#[test]
fn knowledge_search_page_rejects_mixed_revision_and_port_has_explicit_stale_error() {
    assert_eq!(
        KnowledgeSearchPage::new(
            vec![result("resource:v1:document_42")],
            KnowledgeSourceRevision::new("source-revision:v1:projection_9").expect("revision"),
            None,
        )
        .expect_err("mixed revision"),
        KnowledgeSearchError::RevisionMismatch
    );
    assert_eq!(
        KnowledgeSearchPortError::IndexStale.code(),
        "knowledge_search.index_stale"
    );
}

struct FakeKnowledgeSearchPort {
    page: KnowledgeSearchPage,
    seen_actor: RefCell<Option<String>>,
}

impl FakeKnowledgeSearchPort {
    fn new(page: KnowledgeSearchPage) -> Self {
        Self {
            page,
            seen_actor: RefCell::new(None),
        }
    }

    fn seen_actor(&self) -> Option<String> {
        self.seen_actor.borrow().clone()
    }
}

impl KnowledgeSearchPort for FakeKnowledgeSearchPort {
    fn search_current(
        &self,
        context: &TrustedAccessContext,
        _query: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        self.seen_actor
            .replace(Some(context.actor().as_str().to_string()));
        Ok(self.page.clone())
    }
}

fn trusted_context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        vec![ToolScope::Read, ToolScope::Search],
    )
    .expect("context")
}

fn result(resource: &str) -> KnowledgeSearchResult {
    KnowledgeSearchResult::new(
        KnowledgeResourceHandle::new(resource).expect("resource"),
        KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
        KnowledgeSnippet::new("The current document describes the searchable contract.")
            .expect("snippet"),
        KnowledgeCitationAnchor::new("citation:v1:anchor_9").expect("citation"),
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
        KnowledgeSourceKind::Document,
    )
}
