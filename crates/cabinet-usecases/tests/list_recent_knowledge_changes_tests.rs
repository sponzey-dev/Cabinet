use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::knowledge_recent_changes::{
    KnowledgeChangeKind, KnowledgeChangeTimestamp, KnowledgeRecentChange,
    KnowledgeRecentChangeSourceKind, KnowledgeRecentChangesCursor, KnowledgeRecentChangesPage,
    KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError, KnowledgeRecentChangesRequest,
};
use cabinet_ports::knowledge_search::{
    KnowledgeResourceHandle, KnowledgeSnippet, KnowledgeSourceRevision,
};
use cabinet_usecases::list_recent_knowledge_changes::{
    ListRecentKnowledgeChangesError, ListRecentKnowledgeChangesInput,
    ListRecentKnowledgeChangesUsecase,
};

#[test]
fn query_scoped_request_returns_bounded_current_changes() {
    let output = ListRecentKnowledgeChangesUsecase::new()
        .execute(
            ListRecentKnowledgeChangesInput::new(
                query_context(),
                KnowledgeRecentChangesRequest::new(20, None).unwrap(),
            ),
            &FakePort::available(),
        )
        .unwrap();

    assert_eq!(output.page().items().len(), 1);
    assert_eq!(
        output.page().items()[0].kind(),
        KnowledgeChangeKind::Updated
    );
    assert_eq!(
        output.page().items()[0].changed_at().as_str(),
        "2026-08-18T12:00:00Z"
    );
    assert_eq!(
        output.page().source_revision().as_str(),
        "source-revision:v1:current_1"
    );
}

#[test]
fn missing_query_scope_denies_before_recent_change_port_io() {
    let port = FakePort::available();
    let error = ListRecentKnowledgeChangesUsecase::new()
        .execute(
            ListRecentKnowledgeChangesInput::new(
                read_context(),
                KnowledgeRecentChangesRequest::new(20, None).unwrap(),
            ),
            &port,
        )
        .unwrap_err();

    assert_eq!(error, ListRecentKnowledgeChangesError::AccessDenied);
    assert_eq!(port.calls.get(), 0);
}

#[test]
fn recent_change_contract_rejects_unbounded_and_deleted_history_shapes() {
    assert!(KnowledgeRecentChangesRequest::new(0, None).is_err());
    assert!(KnowledgeRecentChangesRequest::new(101, None).is_err());
    assert!(KnowledgeRecentChangesCursor::new("search:v1:page_2").is_err());
    assert!(KnowledgeChangeTimestamp::new("version:42").is_err());
    assert!(KnowledgeChangeKind::from_key("deleted").is_err());
}

struct FakePort {
    calls: std::cell::Cell<u8>,
}

impl FakePort {
    fn available() -> Self {
        Self {
            calls: std::cell::Cell::new(0),
        }
    }
}

impl KnowledgeRecentChangesPort for FakePort {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        self.calls.set(self.calls.get().saturating_add(1));
        Ok(KnowledgeRecentChangesPage::new(
            vec![KnowledgeRecentChange::new(
                KnowledgeResourceHandle::new("resource:v1:document_1").unwrap(),
                KnowledgeRecentChangeSourceKind::Document,
                KnowledgeSnippet::new("Updated current knowledge").unwrap(),
                KnowledgeChangeKind::Updated,
                KnowledgeChangeTimestamp::new("2026-08-18T12:00:00Z").unwrap(),
                KnowledgeSourceRevision::new("source-revision:v1:current_1").unwrap(),
            )],
            KnowledgeSourceRevision::new("source-revision:v1:current_1").unwrap(),
            None,
        )
        .unwrap())
    }
}

fn query_context() -> TrustedAccessContext {
    context(ToolScope::Query)
}

fn read_context() -> TrustedAccessContext {
    context(ToolScope::Read)
}

fn context(scope: ToolScope) -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("owner").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("test").unwrap(),
        vec![scope],
    )
    .unwrap()
}
