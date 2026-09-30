use cabinet_core::public_knowledge_schema::{PublicKnowledgeError, PublicKnowledgeSchema};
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
use cabinet_server::v1_current_knowledge::{
    V1CurrentKnowledgeError, V1CurrentKnowledgeRequest, V1CurrentKnowledgeUsecaseMapper,
};

#[test]
fn v1_current_mapper_reads_opaque_resource_with_trusted_context_and_safe_current_response() {
    let output = V1CurrentKnowledgeUsecaseMapper::new()
        .execute(
            trusted_context(),
            V1CurrentKnowledgeRequest::new("resource:v1:document_42").expect("request"),
            &FakePort::succeeding(),
        )
        .expect("response");

    assert_eq!(output.resource(), "resource:v1:document_42");
    assert_eq!(output.title(), "Cabinet Search Contract");
    assert_eq!(
        output.markdown(),
        "# Cabinet Search Contract\n\nCurrent content."
    );
    assert_eq!(output.source_revision(), "source-revision:v1:projection_8");
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().current_fields()
    );
}

#[test]
fn v1_current_mapper_rejects_raw_locator_and_maps_not_found_and_stale() {
    assert!(V1CurrentKnowledgeRequest::new("docs/private.md").is_err());
    for (failure, expected) in [
        (
            KnowledgeReadPortError::NotFound,
            V1CurrentKnowledgeError::NotFound,
        ),
        (
            KnowledgeReadPortError::IndexStale,
            V1CurrentKnowledgeError::IndexStale,
        ),
    ] {
        let error = V1CurrentKnowledgeUsecaseMapper::new()
            .execute(
                trusted_context(),
                V1CurrentKnowledgeRequest::new("resource:v1:document_42").expect("request"),
                &FakePort::failing(failure),
            )
            .expect_err("mapped failure");
        assert_eq!(error, expected);
    }
}

#[test]
fn v1_current_errors_have_shared_public_meanings() {
    assert_eq!(
        V1CurrentKnowledgeError::InvalidRequest.public_error(),
        PublicKnowledgeError::InvalidRequest
    );
    assert_eq!(
        V1CurrentKnowledgeError::NotFound.public_error(),
        PublicKnowledgeError::NotFound
    );
    assert_eq!(
        V1CurrentKnowledgeError::StorageUnavailable.public_error(),
        PublicKnowledgeError::StorageUnavailable
    );
}

struct FakePort {
    failure: Option<KnowledgeReadPortError>,
}
impl FakePort {
    fn succeeding() -> Self {
        Self { failure: None }
    }
    fn failing(failure: KnowledgeReadPortError) -> Self {
        Self {
            failure: Some(failure),
        }
    }
}
impl KnowledgeReadPort for FakePort {
    fn read_current(
        &self,
        _context: &TrustedAccessContext,
        _resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        Ok(KnowledgeCurrentDocument::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
            KnowledgePresentationTitle::new("Cabinet Search Contract").expect("title"),
            KnowledgeDocumentMarkdown::new("# Cabinet Search Contract\n\nCurrent content.")
                .expect("markdown"),
            KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
        ))
    }
}
fn trusted_context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Read],
    )
    .expect("context")
}
