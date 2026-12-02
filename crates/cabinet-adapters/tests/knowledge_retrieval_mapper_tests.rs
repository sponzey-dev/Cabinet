use cabinet_adapters::knowledge_retrieval_mapper::KnowledgeRetrievalMapper;
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchPage, KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind,
    KnowledgeSourceRevision,
};

#[test]
fn v2_search_page_maps_to_current_allowed_retrieval_candidates_with_opaque_provenance() {
    let page = KnowledgeSearchPage::new(
        vec![KnowledgeSearchResult::new(
            KnowledgeResourceHandle::new("resource:v1:document_42").expect("resource"),
            KnowledgePresentationTitle::new("Safe title").expect("title"),
            KnowledgeSnippet::new("Safe searchable snippet.").expect("snippet"),
            KnowledgeCitationAnchor::new("citation:v1:anchor_1").expect("citation"),
            KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
            KnowledgeSourceKind::Document,
        )],
        KnowledgeSourceRevision::new("source-revision:v1:projection_8").expect("revision"),
        None,
    )
    .expect("page");

    let candidates = KnowledgeRetrievalMapper::new()
        .map_page(&page)
        .expect("candidates");

    assert_eq!(candidates.len(), 1);
    assert_eq!(
        candidates[0].source_id().as_str(),
        "resource:v1:document_42"
    );
    assert_eq!(candidates[0].citation().reference(), "citation:v1:anchor_1");
}
