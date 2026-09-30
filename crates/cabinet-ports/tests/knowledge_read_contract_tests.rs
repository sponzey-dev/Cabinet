use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_read::{
    KnowledgeCurrentDocument, KnowledgeDocumentMarkdown, KnowledgeReadPort, KnowledgeReadPortError,
};
use cabinet_ports::knowledge_search::{
    KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
};
use std::cell::RefCell;

#[test]
fn knowledge_read_port_receives_trusted_context_and_returns_current_safe_document() {
    let port = FakeKnowledgeReadPort::succeeding();
    let document = port
        .read_current(
            &trusted_context(),
            &KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
        )
        .expect("document");

    assert_eq!(port.seen_actor.borrow().as_deref(), Some("actor-1"));
    assert_eq!(document.resource().as_str(), "resource:v1:document_42");
    assert_eq!(document.title().as_str(), "Cabinet Search Contract");
    assert_eq!(
        document.markdown().as_str(),
        "# Cabinet Search Contract\n\nCurrent content."
    );
    assert_eq!(
        document.source_revision().as_str(),
        "source-revision:v1:projection_8"
    );
}

#[test]
fn knowledge_read_values_reject_unsafe_body_and_use_not_found_for_hidden_access() {
    assert!(KnowledgeDocumentMarkdown::new(&"x".repeat(1_048_577)).is_err());
    assert_eq!(
        KnowledgeReadPortError::NotFound.code(),
        "knowledge_read.not_found"
    );
}

struct FakeKnowledgeReadPort {
    document: KnowledgeCurrentDocument,
    seen_actor: RefCell<Option<String>>,
}

impl FakeKnowledgeReadPort {
    fn succeeding() -> Self {
        Self {
            document: KnowledgeCurrentDocument::new(
                KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
                KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
                KnowledgeDocumentMarkdown::new("# Cabinet Search Contract\n\nCurrent content.")
                    .expect("markdown"),
                KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            ),
            seen_actor: RefCell::new(None),
        }
    }
}

impl KnowledgeReadPort for FakeKnowledgeReadPort {
    fn read_current(
        &self,
        context: &TrustedAccessContext,
        _resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        self.seen_actor
            .replace(Some(context.actor().as_str().to_string()));
        Ok(self.document.clone())
    }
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
