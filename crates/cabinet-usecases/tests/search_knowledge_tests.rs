use std::cell::Cell;

use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
    KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind, KnowledgeSourceRevision,
};
use cabinet_usecases::search_knowledge::{
    SearchKnowledgeError, SearchKnowledgeInput, SearchKnowledgeUsecase,
};

#[test]
fn search_knowledge_passes_trusted_context_and_query_to_the_port() {
    let port = FakeKnowledgeSearchPort::succeeding();
    let output = SearchKnowledgeUsecase::new()
        .execute(
            SearchKnowledgeInput::new(trusted_context(), query("cabinet")),
            &port,
        )
        .expect("search");

    assert_eq!(port.call_count.get(), 1);
    assert_eq!(port.seen_actor.borrow().as_deref(), Some("actor-1"));
    assert_eq!(output.page().results().len(), 1);
}

#[test]
fn search_knowledge_maps_stale_and_access_denied_port_failures() {
    for (port_error, expected) in [
        (
            KnowledgeSearchPortError::IndexStale,
            SearchKnowledgeError::IndexStale,
        ),
        (
            KnowledgeSearchPortError::AccessDenied,
            SearchKnowledgeError::AccessDenied,
        ),
    ] {
        let port = FakeKnowledgeSearchPort::failing(port_error);
        let error = SearchKnowledgeUsecase::new()
            .execute(
                SearchKnowledgeInput::new(trusted_context(), query("cabinet")),
                &port,
            )
            .expect_err("mapped failure");
        assert_eq!(error, expected);
        assert_eq!(port.call_count.get(), 1);
    }
}

#[test]
fn search_knowledge_rejects_missing_search_scope_before_port_io() {
    let port = FakeKnowledgeSearchPort::succeeding();
    let context = TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        vec![ToolScope::Read],
    )
    .expect("context");

    let error = SearchKnowledgeUsecase::new()
        .execute(SearchKnowledgeInput::new(context, query("cabinet")), &port)
        .expect_err("missing search scope");

    assert_eq!(error, SearchKnowledgeError::AccessDenied);
    assert_eq!(port.call_count.get(), 0);
}

struct FakeKnowledgeSearchPort {
    page: KnowledgeSearchPage,
    failure: Option<KnowledgeSearchPortError>,
    call_count: Cell<usize>,
    seen_actor: std::cell::RefCell<Option<String>>,
}

impl FakeKnowledgeSearchPort {
    fn succeeding() -> Self {
        Self {
            page: page(),
            failure: None,
            call_count: Cell::new(0),
            seen_actor: std::cell::RefCell::new(None),
        }
    }

    fn failing(failure: KnowledgeSearchPortError) -> Self {
        Self {
            failure: Some(failure),
            ..Self::succeeding()
        }
    }
}

impl KnowledgeSearchPort for FakeKnowledgeSearchPort {
    fn search_current(
        &self,
        context: &TrustedAccessContext,
        _query: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        self.call_count.set(self.call_count.get() + 1);
        self.seen_actor
            .replace(Some(context.actor().as_str().to_string()));
        self.failure.map_or_else(|| Ok(self.page.clone()), Err)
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

fn query(value: &str) -> KnowledgeSearchQuery {
    KnowledgeSearchQuery::new(value, vec![KnowledgeSourceKind::Document], 20, None).expect("query")
}

fn page() -> KnowledgeSearchPage {
    let revision =
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision");
    KnowledgeSearchPage::new(
        vec![KnowledgeSearchResult::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
            KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
            KnowledgeSnippet::new("The current document describes the searchable contract.")
                .expect("snippet"),
            KnowledgeCitationAnchor::new("citation:v1:anchor_9").expect("citation"),
            revision.clone(),
            KnowledgeSourceKind::Document,
        )],
        revision,
        None,
    )
    .expect("page")
}
