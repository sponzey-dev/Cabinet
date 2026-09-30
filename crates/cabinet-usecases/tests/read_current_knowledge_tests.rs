use std::cell::{Cell, RefCell};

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
use cabinet_usecases::read_current_knowledge::{
    ReadCurrentKnowledgeError, ReadCurrentKnowledgeInput, ReadCurrentKnowledgeUsecase,
};

#[test]
fn read_current_knowledge_passes_trusted_context_and_opaque_handle_to_port() {
    let port = FakeKnowledgeReadPort::succeeding();
    let output = ReadCurrentKnowledgeUsecase::new()
        .execute(
            ReadCurrentKnowledgeInput::new(
                trusted_context(),
                KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
            ),
            &port,
        )
        .expect("current document");

    assert_eq!(port.call_count.get(), 1);
    assert_eq!(port.seen_actor.borrow().as_deref(), Some("actor-1"));
    assert_eq!(
        output.document().title().as_str(),
        "Cabinet Search Contract"
    );
}

#[test]
fn read_current_knowledge_maps_not_found_and_stale_port_failures() {
    for (port_error, expected) in [
        (
            KnowledgeReadPortError::NotFound,
            ReadCurrentKnowledgeError::NotFound,
        ),
        (
            KnowledgeReadPortError::IndexStale,
            ReadCurrentKnowledgeError::IndexStale,
        ),
    ] {
        let port = FakeKnowledgeReadPort::failing(port_error);
        let error = ReadCurrentKnowledgeUsecase::new()
            .execute(
                ReadCurrentKnowledgeInput::new(
                    trusted_context(),
                    KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
                ),
                &port,
            )
            .expect_err("mapped error");
        assert_eq!(error, expected);
    }
}

#[test]
fn read_current_knowledge_rejects_missing_read_scope_before_port_io() {
    let port = FakeKnowledgeReadPort::succeeding();
    let context = TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        vec![ToolScope::Search],
    )
    .expect("context");

    let error = ReadCurrentKnowledgeUsecase::new()
        .execute(
            ReadCurrentKnowledgeInput::new(
                context,
                KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
            ),
            &port,
        )
        .expect_err("missing read scope");

    assert_eq!(error, ReadCurrentKnowledgeError::AccessDenied);
    assert_eq!(port.call_count.get(), 0);
}

struct FakeKnowledgeReadPort {
    document: KnowledgeCurrentDocument,
    failure: Option<KnowledgeReadPortError>,
    call_count: Cell<usize>,
    seen_actor: RefCell<Option<String>>,
}

impl FakeKnowledgeReadPort {
    fn succeeding() -> Self {
        Self {
            document: document(),
            failure: None,
            call_count: Cell::new(0),
            seen_actor: RefCell::new(None),
        }
    }

    fn failing(failure: KnowledgeReadPortError) -> Self {
        Self {
            failure: Some(failure),
            ..Self::succeeding()
        }
    }
}

impl KnowledgeReadPort for FakeKnowledgeReadPort {
    fn read_current(
        &self,
        context: &TrustedAccessContext,
        _resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        self.call_count.set(self.call_count.get() + 1);
        self.seen_actor
            .replace(Some(context.actor().as_str().to_string()));
        self.failure.map_or_else(|| Ok(self.document.clone()), Err)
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

fn document() -> KnowledgeCurrentDocument {
    KnowledgeCurrentDocument::new(
        KnowledgeResourceHandle::new("resource:v1:document_42").expect("handle"),
        KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
        KnowledgeDocumentMarkdown::new("# Cabinet Search Contract\n\nCurrent content.")
            .expect("markdown"),
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
    )
}
