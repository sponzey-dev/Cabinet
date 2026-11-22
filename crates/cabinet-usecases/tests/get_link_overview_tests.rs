use cabinet_domain::document::DocumentId;
use cabinet_domain::link::{Backlink, SourceRange};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::link_index::{
    BacklinkPage, BacklinkPageReader, BacklinkPageRequest, LinkIndexError,
};
use cabinet_usecases::graph::{GetLinkOverviewInput, GetLinkOverviewUsecase};

struct FakeBacklinkPageReader {
    records: Vec<Backlink>,
}

impl BacklinkPageReader for FakeBacklinkPageReader {
    fn list_backlinks_page(
        &self,
        _workspace_id: &WorkspaceId,
        _target_document_id: &DocumentId,
        request: BacklinkPageRequest,
    ) -> Result<BacklinkPage, LinkIndexError> {
        let start = request.offset();
        let end = (start + request.limit()).min(self.records.len());
        let records = self.records[start..end].to_vec();
        let next_offset = (end < self.records.len()).then_some(end);
        Ok(BacklinkPage::new(records, next_offset))
    }
}

#[test]
fn get_link_overview_returns_a_bounded_page_and_cursor() {
    let reader = FakeBacklinkPageReader {
        records: (0..75).map(backlink).collect(),
    };

    let first = GetLinkOverviewUsecase::new()
        .execute(
            GetLinkOverviewInput::new("workspace-1", "target-doc", None, 50),
            &reader,
        )
        .expect("first page");
    assert_eq!(first.backlinks().len(), 50);
    assert_eq!(first.next_cursor(), Some("50"));

    let second = GetLinkOverviewUsecase::new()
        .execute(
            GetLinkOverviewInput::new("workspace-1", "target-doc", first.next_cursor(), 50),
            &reader,
        )
        .expect("second page");
    assert_eq!(second.backlinks().len(), 25);
    assert_eq!(second.next_cursor(), None);
}

#[test]
fn get_link_overview_rejects_invalid_identity_cursor_and_limit_before_calling_reader() {
    let reader = FakeBacklinkPageReader { records: vec![] };
    for input in [
        GetLinkOverviewInput::new("", "target-doc", None, 50),
        GetLinkOverviewInput::new("workspace-1", "", None, 50),
        GetLinkOverviewInput::new("workspace-1", "target-doc", Some("not-a-number"), 50),
        GetLinkOverviewInput::new("workspace-1", "target-doc", None, 0),
        GetLinkOverviewInput::new("workspace-1", "target-doc", None, 501),
    ] {
        assert_eq!(
            GetLinkOverviewUsecase::new()
                .execute(input, &reader)
                .unwrap_err()
                .code(),
            "link_overview.invalid_input"
        );
    }
}

fn backlink(index: usize) -> Backlink {
    Backlink::new(
        DocumentId::new(&format!("source-{index:03}")).expect("source"),
        DocumentId::new("target-doc").expect("target"),
        SourceRange::new(index, index + 1).expect("range"),
    )
}

#[test]
fn current_overview_uses_current_titles_excludes_deleted_sources_and_deduplicates() {
    let reader = FakeBacklinkPageReader {
        records: vec![backlink(0), backlink(0), backlink(1)],
    };
    let documents = FakeCurrentDocuments { existing: true };
    let authority = FakeCurrentSource::default();
    let output = GetLinkOverviewUsecase::new()
        .execute_current(
            GetLinkOverviewInput::new("workspace-1", "target-doc", None, 50),
            &reader,
            &documents,
            &authority,
            &authority,
        )
        .expect("current overview");
    assert_eq!(output.sources().len(), 1);
    assert_eq!(output.sources()[0].id().as_str(), "source-000");
    assert_eq!(output.sources()[0].title().as_str(), "현재 제목");
    assert_eq!(output.next_cursor(), None);
}

#[test]
fn missing_current_target_is_not_a_successful_empty_overview() {
    let reader = FakeBacklinkPageReader { records: vec![] };
    let authority = FakeCurrentSource::default();
    let result = GetLinkOverviewUsecase::new().execute_current(
        GetLinkOverviewInput::new("workspace-1", "target-doc", None, 50),
        &reader,
        &FakeCurrentDocuments { existing: false },
        &authority,
        &authority,
    );
    assert_eq!(
        result.unwrap_err().code(),
        "link_overview.document_not_found"
    );
}

#[test]
fn stale_missing_or_unhealthy_source_authority_is_not_a_successful_empty_list() {
    use cabinet_domain::{graph::GraphProjectionStatus, version::VersionId};
    let mut stale = FakeCurrentSource::default();
    stale.version = Some(VersionId::new("v2").unwrap());
    let mut no_version = FakeCurrentSource::default();
    no_version.version = None;
    let mut no_graph = FakeCurrentSource::default();
    no_graph.record = None;
    let unhealthy = FakeCurrentSource::with_edges(vec![], GraphProjectionStatus::Degraded);
    for authority in [stale, no_version, no_graph, unhealthy] {
        assert_eq!(
            current_query(&authority, None).unwrap_err().code(),
            "link_overview.projection_unavailable"
        );
    }
}

#[test]
fn current_relation_must_be_a_source_owned_document_link_to_the_exact_target() {
    use cabinet_domain::graph::{GraphEdge, GraphEdgeKind, GraphProjectionStatus};
    for edges in [
        vec![],
        vec![
            GraphEdge::new(
                "canvas",
                "source-000".into(),
                "target-doc".into(),
                GraphEdgeKind::CanvasRelation,
            )
            .unwrap(),
        ],
        vec![
            GraphEdge::new(
                "foreign",
                "target-doc".into(),
                "target-doc".into(),
                GraphEdgeKind::DocumentLink,
            )
            .unwrap(),
        ],
        vec![
            GraphEdge::new(
                "self",
                "source-000".into(),
                "source-000".into(),
                GraphEdgeKind::DocumentLink,
            )
            .unwrap(),
        ],
    ] {
        let authority = FakeCurrentSource::with_edges(edges, GraphProjectionStatus::Clean);
        assert!(
            current_query(&authority, None)
                .unwrap()
                .sources()
                .is_empty()
        );
    }
}

#[test]
fn filtered_current_pages_keep_the_raw_continuation_without_scanning_following_pages() {
    let authority = FakeCurrentSource::default();
    let first = current_query(&authority, None).unwrap();
    assert_eq!(first.sources().len(), 1);
    assert_eq!(first.next_cursor(), Some("50"));
    let second = current_query(&authority, first.next_cursor()).unwrap();
    assert!(second.sources().is_empty());
    assert_eq!(second.next_cursor(), None);
}

fn current_query(
    authority: &FakeCurrentSource,
    cursor: Option<&str>,
) -> Result<
    cabinet_usecases::graph::GetCurrentLinkOverviewOutput,
    cabinet_usecases::graph::GetLinkOverviewError,
> {
    GetLinkOverviewUsecase::new().execute_current(
        GetLinkOverviewInput::new("workspace-1", "target-doc", cursor, 50),
        &FakeBacklinkPageReader {
            records: (0..75).map(backlink).collect(),
        },
        &FakeCurrentDocuments { existing: true },
        authority,
        authority,
    )
}

struct FakeCurrentSource {
    record: Option<cabinet_ports::graph_projection::GraphProjectionRecord>,
    version: Option<cabinet_domain::version::VersionId>,
}
impl Default for FakeCurrentSource {
    fn default() -> Self {
        use cabinet_domain::graph::{GraphEdge, GraphEdgeKind, GraphProjectionStatus};
        Self::with_edges(
            vec![
                GraphEdge::new(
                    "link-0",
                    "source-000".into(),
                    "target-doc".into(),
                    GraphEdgeKind::DocumentLink,
                )
                .unwrap(),
            ],
            GraphProjectionStatus::Clean,
        )
    }
}
impl FakeCurrentSource {
    fn with_edges(
        edges: Vec<cabinet_domain::graph::GraphEdge>,
        status: cabinet_domain::graph::GraphProjectionStatus,
    ) -> Self {
        use cabinet_domain::{
            graph::{GraphNode, KnowledgeGraph},
            version::VersionId,
        };
        use cabinet_ports::graph_projection::GraphProjectionRecord;
        let source = DocumentId::new("source-000").unwrap();
        Self {
            record: Some(
                GraphProjectionRecord::new_with_revision(
                    KnowledgeGraph::new_with_center(
                        source.clone(),
                        vec![
                            GraphNode::new_document(source),
                            GraphNode::new_document(DocumentId::new("target-doc").unwrap()),
                        ],
                        edges,
                        status,
                    )
                    .unwrap(),
                    "v1",
                )
                .unwrap(),
            ),
            version: Some(VersionId::new("v1").unwrap()),
        }
    }
}
impl cabinet_ports::graph_projection::GraphProjectionStore for FakeCurrentSource {
    fn replace_projection(
        &mut self,
        _: &WorkspaceId,
        _: cabinet_ports::graph_projection::GraphProjectionRecord,
    ) -> Result<(), cabinet_ports::graph_projection::GraphProjectionError> {
        panic!("query cannot write")
    }
    fn get_projection(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
    ) -> Result<
        Option<cabinet_ports::graph_projection::GraphProjectionRecord>,
        cabinet_ports::graph_projection::GraphProjectionError,
    > {
        assert_eq!(id.as_str(), "source-000");
        Ok(self.record.clone())
    }
}
impl cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort
    for FakeCurrentSource
{
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
    ) -> Result<
        Option<cabinet_domain::version::VersionId>,
        cabinet_ports::current_document_version::CurrentDocumentVersionPointerError,
    > {
        assert_eq!(id.as_str(), "source-000");
        Ok(self.version.clone())
    }
    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&cabinet_domain::version::VersionId>,
        _: cabinet_domain::version::VersionId,
    ) -> Result<(), cabinet_ports::current_document_version::CurrentDocumentVersionPointerError>
    {
        panic!("query cannot write")
    }
}

struct FakeCurrentDocuments {
    existing: bool,
}
impl cabinet_ports::document_repository::DocumentRepository for FakeCurrentDocuments {
    fn get_current_by_id(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
    ) -> Result<
        Option<cabinet_ports::document_repository::CurrentDocumentRecord>,
        cabinet_ports::document_repository::DocumentRepositoryError,
    > {
        use cabinet_domain::document::{
            DocumentBody, DocumentBodyPolicy, DocumentMetadata, DocumentPath, DocumentTitle,
        };
        if !self.existing || !["target-doc", "source-000"].contains(&id.as_str()) {
            return Ok(None);
        }
        let body = DocumentBody::new(
            "# 현재 제목\nprivate-body",
            DocumentBodyPolicy::new(4096).unwrap(),
        )
        .unwrap();
        Ok(Some(
            cabinet_ports::document_repository::CurrentDocumentRecord::new(
                DocumentMetadata::new(
                    id.clone(),
                    DocumentTitle::new("stale metadata").unwrap(),
                    DocumentPath::new("notes/source.md").unwrap(),
                )
                .unwrap(),
                cabinet_domain::version::CurrentDocumentSnapshot::new(id.clone(), body),
            )
            .unwrap(),
        ))
    }
    fn put_current(
        &mut self,
        _: &WorkspaceId,
        _: cabinet_ports::document_repository::CurrentDocumentRecord,
    ) -> Result<(), cabinet_ports::document_repository::DocumentRepositoryError> {
        panic!("query cannot write")
    }
    fn get_current_by_path(
        &self,
        _: &WorkspaceId,
        _: &cabinet_domain::document::DocumentPath,
    ) -> Result<
        Option<cabinet_ports::document_repository::CurrentDocumentRecord>,
        cabinet_ports::document_repository::DocumentRepositoryError,
    > {
        panic!("query must use identity")
    }
    fn delete_current(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<(), cabinet_ports::document_repository::DocumentRepositoryError> {
        panic!("query cannot delete")
    }
}
