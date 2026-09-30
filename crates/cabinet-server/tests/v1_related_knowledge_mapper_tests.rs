use cabinet_core::public_knowledge_schema::{PublicKnowledgeError, PublicKnowledgeSchema};
use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_related::{
    KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelationKind,
};
use cabinet_ports::knowledge_search::{
    KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
};
use cabinet_server::v1_related_knowledge::{
    V1RelatedKnowledgeError, V1RelatedKnowledgeOutputMapper, V1RelatedKnowledgeRequest,
    V1RelatedKnowledgeRequestMapper,
};
use cabinet_usecases::list_related_knowledge::ListRelatedKnowledgeError;

#[test]
fn v1_related_mapper_accepts_only_opaque_resource_and_bounded_limit() {
    V1RelatedKnowledgeRequestMapper::new()
        .map(
            context(),
            V1RelatedKnowledgeRequest::new("resource:v1:document_42", 20).expect("request"),
        )
        .expect("related input");
    assert!(V1RelatedKnowledgeRequest::new("docs/private.md", 20).is_err());
    assert!(V1RelatedKnowledgeRequest::new("resource:v1:document_42", 0).is_err());
    assert!(V1RelatedKnowledgeRequest::new("resource:v1:document_42", 101).is_err());
}

#[test]
fn v1_related_error_mapping_preserves_common_access_denial() {
    let mapped =
        V1RelatedKnowledgeError::from_usecase_error(ListRelatedKnowledgeError::AccessDenied);
    assert_eq!(mapped, V1RelatedKnowledgeError::AccessDenied);
    assert_eq!(mapped.public_error(), PublicKnowledgeError::AccessDenied);
}

#[test]
fn v1_related_mapper_rejects_an_mcp_audience() {
    let wrong_context = TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("mcp").expect("audience"),
        vec![ToolScope::Read],
    )
    .expect("context");
    assert_eq!(
        V1RelatedKnowledgeRequestMapper::new()
            .map(
                wrong_context,
                V1RelatedKnowledgeRequest::new("resource:v1:document_42", 20).expect("request"),
            )
            .expect_err("wrong audience"),
        V1RelatedKnowledgeError::AccessDenied
    );
}

#[test]
fn v1_related_output_uses_the_shared_safe_schema() {
    let page = KnowledgeRelatedPage::new(
        vec![KnowledgeRelatedItem::new(
            KnowledgeResourceHandle::new("resource:v1:document_17").expect("resource"),
            KnowledgePresentationTitle::new("Related note").expect("title"),
            KnowledgeRelationKind::IncomingLink,
        )],
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
    )
    .expect("page");
    let output = V1RelatedKnowledgeOutputMapper::new().map(&page);
    assert_eq!(
        output.schema_fields(),
        PublicKnowledgeSchema::v1().related_fields()
    );
    assert_eq!(output.items()[0].resource(), "resource:v1:document_17");
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Read],
    )
    .expect("context")
}
