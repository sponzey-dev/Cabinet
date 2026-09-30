use std::cell::RefCell;

use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_related::{
    KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelatedPort, KnowledgeRelatedPortError,
    KnowledgeRelatedRequest, KnowledgeRelationKind, MAX_KNOWLEDGE_RELATED_LIMIT,
};
use cabinet_ports::knowledge_search::{
    KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
};

#[test]
fn knowledge_related_port_receives_trusted_context_and_returns_safe_current_references() {
    let port = FakeKnowledgeRelatedPort::succeeding();
    let page = port
        .list_current_related(
            &trusted_context(),
            KnowledgeRelatedRequest::new(resource("document_42"), 10).expect("request"),
        )
        .expect("current relations");

    assert_eq!(port.seen_actor.borrow().as_deref(), Some("actor-1"));
    assert_eq!(page.items().len(), 1);
    assert_eq!(
        page.items()[0].resource().as_str(),
        "resource:v1:document_17"
    );
    assert_eq!(page.items()[0].title().as_str(), "Search Performance Notes");
    assert_eq!(page.items()[0].kind(), KnowledgeRelationKind::IncomingLink);
    assert_eq!(
        page.source_revision().as_str(),
        "source-revision:v1:projection_8"
    );
}

#[test]
fn knowledge_related_contract_bounds_requests_and_fails_closed_for_hidden_or_stale_state() {
    assert!(KnowledgeRelatedRequest::new(resource("document_42"), 0).is_err());
    assert!(
        KnowledgeRelatedRequest::new(resource("document_42"), MAX_KNOWLEDGE_RELATED_LIMIT + 1)
            .is_err()
    );
    assert!(
        KnowledgeRelatedPage::new(
            (0..=MAX_KNOWLEDGE_RELATED_LIMIT)
                .map(|index| {
                    KnowledgeRelatedItem::new(
                        resource(&format!("document_{index}")),
                        KnowledgePresentationTitle::new("Related document").expect("title"),
                        KnowledgeRelationKind::OutgoingLink,
                    )
                })
                .collect(),
            KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
        )
        .is_err()
    );
    assert_eq!(
        KnowledgeRelatedPortError::NotFound.code(),
        "knowledge_related.not_found"
    );
    assert_eq!(
        KnowledgeRelatedPortError::IndexStale.code(),
        "knowledge_related.index_stale"
    );
}

struct FakeKnowledgeRelatedPort {
    page: KnowledgeRelatedPage,
    seen_actor: RefCell<Option<String>>,
}

impl FakeKnowledgeRelatedPort {
    fn succeeding() -> Self {
        Self {
            page: KnowledgeRelatedPage::new(
                vec![KnowledgeRelatedItem::new(
                    resource("document_17"),
                    KnowledgePresentationTitle::new("Search Performance Notes").expect("title"),
                    KnowledgeRelationKind::IncomingLink,
                )],
                KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            )
            .expect("page"),
            seen_actor: RefCell::new(None),
        }
    }
}

impl KnowledgeRelatedPort for FakeKnowledgeRelatedPort {
    fn list_current_related(
        &self,
        context: &TrustedAccessContext,
        _request: KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        self.seen_actor
            .replace(Some(context.actor().as_str().to_string()));
        Ok(self.page.clone())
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
