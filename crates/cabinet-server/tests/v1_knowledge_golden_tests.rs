use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::knowledge_read::{
    KnowledgeCurrentDocument, KnowledgeDocumentMarkdown, KnowledgeReadPort, KnowledgeReadPortError,
};
use cabinet_ports::knowledge_related::{
    KnowledgeRelatedItem, KnowledgeRelatedPage, KnowledgeRelationKind,
};
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchResult,
    KnowledgeSnippet, KnowledgeSourceKind, KnowledgeSourceRevision,
};
use cabinet_server::v1_current_knowledge::{
    V1CurrentKnowledgeRequest, V1CurrentKnowledgeUsecaseMapper,
};
use cabinet_server::v1_knowledge_golden::V1KnowledgeGoldenRenderer;
use cabinet_server::v1_knowledge_search::{
    V1KnowledgeSearchRequest, V1KnowledgeSearchSource, V1KnowledgeSearchUsecaseMapper,
};
use cabinet_server::v1_related_knowledge::V1RelatedKnowledgeOutputMapper;

#[test]
fn v1_golden_renderer_fixes_safe_field_order_and_excludes_private_identifiers() {
    let search = V1KnowledgeSearchUsecaseMapper::new()
        .execute(
            server_context(),
            V1KnowledgeSearchRequest::new(
                "Cabinet",
                vec![V1KnowledgeSearchSource::Document],
                20,
                None,
            )
            .expect("request"),
            &SearchPort,
        )
        .expect("search");
    let current = V1CurrentKnowledgeUsecaseMapper::new()
        .execute(
            server_context(),
            V1CurrentKnowledgeRequest::new("resource:v1:document_42").expect("request"),
            &ReadPort,
        )
        .expect("current");
    let related = V1RelatedKnowledgeOutputMapper::new().map(&related_page());

    let golden = V1KnowledgeGoldenRenderer::new();
    let rendered = format!(
        "{}\n---\n{}\n---\n{}",
        golden.search(&search),
        golden.current(&current),
        golden.related(&related)
    );

    assert_eq!(
        rendered,
        concat!(
            "v1.search\n",
            "items[0].resource=\"resource:v1:document_42\"\n",
            "items[0].title=\"Safe title\"\n",
            "items[0].snippet=\"Safe snippet\"\n",
            "items[0].citation=\"citation:v1:anchor_1\"\n",
            "items[0].source=document\n",
            "source_revision=\"source-revision:v1:projection_8\"\n",
            "next_cursor=\"search:v1:page_2\"\n",
            "---\n",
            "v1.current\n",
            "resource=\"resource:v1:document_42\"\n",
            "title=\"Safe title\"\n",
            "markdown=\"# Safe\\n\"\n",
            "source_revision=\"source-revision:v1:projection_8\"\n",
            "---\n",
            "v1.related\n",
            "items[0].resource=\"resource:v1:document_17\"\n",
            "items[0].title=\"Related note\"\n",
            "items[0].relation_kind=outgoing_link\n",
            "source_revision=\"source-revision:v1:projection_8\""
        )
    );
    for private_value in ["private/path.md", "document_id", "version_id", "write"] {
        assert!(!rendered.contains(private_value));
    }
}

struct SearchPort;
impl KnowledgeSearchPort for SearchPort {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_search::KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        Ok(KnowledgeSearchPage::new(
            vec![KnowledgeSearchResult::new(
                resource("document_42"),
                title("Safe title"),
                KnowledgeSnippet::new("Safe snippet").expect("snippet"),
                KnowledgeCitationAnchor::new("citation:v1:anchor_1").expect("citation"),
                revision(),
                KnowledgeSourceKind::Document,
            )],
            revision(),
            Some(
                cabinet_ports::knowledge_search::KnowledgeSearchCursor::new("search:v1:page_2")
                    .expect("cursor"),
            ),
        )
        .expect("page"))
    }
}

struct ReadPort;
impl KnowledgeReadPort for ReadPort {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        Ok(KnowledgeCurrentDocument::new(
            resource("document_42"),
            title("Safe title"),
            KnowledgeDocumentMarkdown::new("# Safe\n").expect("markdown"),
            revision(),
        ))
    }
}

fn related_page() -> KnowledgeRelatedPage {
    KnowledgeRelatedPage::new(
        vec![KnowledgeRelatedItem::new(
            resource("document_17"),
            title("Related note"),
            KnowledgeRelationKind::OutgoingLink,
        )],
        revision(),
    )
    .expect("page")
}

fn server_context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-server").expect("audience"),
        vec![ToolScope::Read, ToolScope::Search, ToolScope::Query],
    )
    .expect("context")
}

fn resource(value: &str) -> KnowledgeResourceHandle {
    KnowledgeResourceHandle::new(&format!("resource:v1:{value}")).expect("resource")
}

fn title(value: &str) -> KnowledgePresentationTitle {
    KnowledgePresentationTitle::new(value).expect("title")
}

fn revision() -> KnowledgeSourceRevision {
    KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision")
}
