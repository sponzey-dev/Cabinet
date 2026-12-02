use std::cell::{Cell, RefCell};

use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_related::{
    KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelatedPort, KnowledgeRelatedPortError,
    KnowledgeRelatedRequest, KnowledgeRelationKind,
};
use cabinet_ports::knowledge_search::{
    KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
};
use cabinet_usecases::list_related_knowledge::{
    ListRelatedKnowledgeError, ListRelatedKnowledgeInput, ListRelatedKnowledgeUsecase,
};

#[test]
fn list_related_knowledge_passes_trusted_context_and_opaque_request_to_port() {
    let port = FakeKnowledgeRelatedPort::succeeding();
    let output = ListRelatedKnowledgeUsecase::new()
        .execute(
            ListRelatedKnowledgeInput::new(
                trusted_context(),
                KnowledgeRelatedRequest::new(resource("document_42"), 10).expect("request"),
            ),
            &port,
        )
        .expect("related knowledge");

    assert_eq!(port.call_count.get(), 1);
    assert_eq!(port.seen_actor.borrow().as_deref(), Some("actor-1"));
    assert_eq!(
        output.page().items()[0].kind(),
        KnowledgeRelationKind::OutgoingLink
    );
}

#[test]
fn list_related_knowledge_maps_not_found_and_stale_port_failures() {
    for (port_error, expected) in [
        (
            KnowledgeRelatedPortError::NotFound,
            ListRelatedKnowledgeError::NotFound,
        ),
        (
            KnowledgeRelatedPortError::IndexStale,
            ListRelatedKnowledgeError::IndexStale,
        ),
    ] {
        let port = FakeKnowledgeRelatedPort::failing(port_error);
        let error = ListRelatedKnowledgeUsecase::new()
            .execute(
                ListRelatedKnowledgeInput::new(
                    trusted_context(),
                    KnowledgeRelatedRequest::new(resource("document_42"), 10).expect("request"),
                ),
                &port,
            )
            .expect_err("mapped error");
        assert_eq!(error, expected);
    }
}

#[test]
fn list_related_knowledge_rejects_missing_read_scope_before_port_io() {
    let port = FakeKnowledgeRelatedPort::succeeding();
    let context = TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        vec![ToolScope::Search],
    )
    .expect("context");

    let error = ListRelatedKnowledgeUsecase::new()
        .execute(
            ListRelatedKnowledgeInput::new(
                context,
                KnowledgeRelatedRequest::new(resource("document_42"), 10).expect("request"),
            ),
            &port,
        )
        .expect_err("missing read scope");

    assert_eq!(error, ListRelatedKnowledgeError::AccessDenied);
    assert_eq!(port.call_count.get(), 0);
}

struct FakeKnowledgeRelatedPort {
    page: KnowledgeRelatedPage,
    failure: Option<KnowledgeRelatedPortError>,
    call_count: Cell<usize>,
    seen_actor: RefCell<Option<String>>,
}

impl FakeKnowledgeRelatedPort {
    fn succeeding() -> Self {
        Self {
            page: KnowledgeRelatedPage::new(
                vec![KnowledgeRelatedItem::new(
                    resource("document_17"),
                    KnowledgePresentationTitle::new("Search Performance Notes").expect("title"),
                    KnowledgeRelationKind::OutgoingLink,
                )],
                KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            )
            .expect("page"),
            failure: None,
            call_count: Cell::new(0),
            seen_actor: RefCell::new(None),
        }
    }

    fn failing(failure: KnowledgeRelatedPortError) -> Self {
        Self {
            failure: Some(failure),
            ..Self::succeeding()
        }
    }
}

impl KnowledgeRelatedPort for FakeKnowledgeRelatedPort {
    fn list_current_related(
        &self,
        context: &TrustedAccessContext,
        _request: KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        self.call_count.set(self.call_count.get() + 1);
        self.seen_actor
            .replace(Some(context.actor().as_str().to_string()));
        self.failure.map_or_else(|| Ok(self.page.clone()), Err)
    }
}

fn resource(suffix: &str) -> KnowledgeResourceHandle {
    KnowledgeResourceHandle::new(&format!("resource:v1:{suffix}")).expect("handle")
}

fn trusted_context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        vec![ToolScope::Read],
    )
    .expect("context")
}
