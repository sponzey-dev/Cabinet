use cabinet_domain::{
    document::DocumentId,
    graph::{GraphEdge, GraphEdgeKind, GraphNode, GraphProjectionStatus, KnowledgeGraph},
    link::{Backlink, SourceRange},
    version::VersionId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    current_document_version::{
        CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
    },
    document_existence::{DocumentExistenceError, DocumentExistenceReader},
    graph_projection::{GraphProjectionError, GraphProjectionRecord, GraphProjectionStore},
    link_index::{BacklinkPage, BacklinkPageReader, BacklinkPageRequest, LinkIndexError},
};
use cabinet_usecases::graph::{
    GetLocalKnowledgeGraphInput, GetLocalKnowledgeGraphUsecase, LocalGraphDirection,
};
use std::cell::Cell;

#[test]
fn current_incoming_query_joins_source_owned_relations_through_only_read_ports() {
    let links = Links(Cell::new(0));
    let result = GetLocalKnowledgeGraphUsecase::new()
        .execute_with_current_incoming(
            input(LocalGraphDirection::Both),
            &store(),
            &links,
            &Current(true),
            &Versions(false),
        )
        .unwrap();
    assert_eq!(result.graph().nodes().len(), 2);
    assert_eq!(result.graph().edges().len(), 2);
    assert_eq!(links.0.get(), 1);
    assert!(
        result
            .graph()
            .edges()
            .iter()
            .all(|e| e.source_id() == "source" && e.target_id() == "target")
    );
}

#[test]
fn deleted_or_stale_sources_are_excluded_and_outgoing_does_not_query_backlinks() {
    for (exists, stale) in [(false, false), (true, true)] {
        let result = GetLocalKnowledgeGraphUsecase::new()
            .execute_with_current_incoming(
                input(LocalGraphDirection::Incoming),
                &store(),
                &Links(Cell::new(0)),
                &Current(exists),
                &Versions(stale),
            )
            .unwrap();
        assert_eq!(result.graph().nodes().len(), 1);
        assert!(result.graph().edges().is_empty());
        if stale {
            assert_eq!(result.graph().status(), GraphProjectionStatus::Degraded);
        }
    }
    let links = Links(Cell::new(0));
    let outgoing = GetLocalKnowledgeGraphUsecase::new()
        .execute_with_current_incoming(
            input(LocalGraphDirection::Outgoing),
            &store(),
            &links,
            &Current(true),
            &Versions(false),
        )
        .unwrap();
    assert!(outgoing.graph().edges().is_empty());
    assert_eq!(links.0.get(), 0);
}

fn input(direction: LocalGraphDirection) -> GetLocalKnowledgeGraphInput {
    GetLocalKnowledgeGraphInput::new("workspace-1", "target", 1, direction, true, true, 100, 200)
}
fn doc(s: &str) -> DocumentId {
    DocumentId::new(s).unwrap()
}
fn store() -> MemoryGraphStore {
    let mut store = MemoryGraphStore::default();
    for (center, nodes, edges, revision) in [
        (
            "target",
            vec![GraphNode::new_document(doc("target"))],
            vec![],
            "target-v1",
        ),
        (
            "source",
            vec![
                GraphNode::new_document(doc("source")),
                GraphNode::new_document(doc("target")),
            ],
            (0..2)
                .map(|n| {
                    GraphEdge::new(
                        &format!("link-{n}"),
                        "source".into(),
                        "target".into(),
                        GraphEdgeKind::DocumentLink,
                    )
                    .unwrap()
                })
                .collect(),
            "source-v1",
        ),
    ] {
        store
            .replace_projection(
                &WorkspaceId::new("workspace-1").unwrap(),
                GraphProjectionRecord::new_with_revision(
                    KnowledgeGraph::new_with_center(
                        doc(center),
                        nodes,
                        edges,
                        GraphProjectionStatus::Clean,
                    )
                    .unwrap(),
                    revision,
                )
                .unwrap(),
            )
            .unwrap();
    }
    store
}
#[derive(Default)]
struct MemoryGraphStore(Vec<GraphProjectionRecord>);
impl GraphProjectionStore for MemoryGraphStore {
    fn replace_projection(
        &mut self,
        _: &WorkspaceId,
        record: GraphProjectionRecord,
    ) -> Result<(), GraphProjectionError> {
        self.0
            .retain(|old| old.graph().center_document_id() != record.graph().center_document_id());
        self.0.push(record);
        Ok(())
    }
    fn get_projection(
        &self,
        _: &WorkspaceId,
        center: &DocumentId,
    ) -> Result<Option<GraphProjectionRecord>, GraphProjectionError> {
        Ok(self
            .0
            .iter()
            .find(|record| record.graph().center_document_id() == center)
            .cloned())
    }
}
struct Current(bool);
impl DocumentExistenceReader for Current {
    fn exists(&self, _: &WorkspaceId, id: &DocumentId) -> Result<bool, DocumentExistenceError> {
        Ok(id.as_str() == "target" || self.0)
    }
}
struct Versions(bool);
impl CurrentDocumentVersionPointerPort for Versions {
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(Some(
            VersionId::new(if id.as_str() == "target" { "target-v1" } else if self.0 { "source-v2" } else { "source-v1" }).unwrap(),
        ))
    }
    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&VersionId>,
        _: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        panic!("query cannot write pointers")
    }
}
struct Links(Cell<usize>);
impl BacklinkPageReader for Links {
    fn list_backlinks_page(
        &self,
        _: &WorkspaceId,
        target: &DocumentId,
        request: BacklinkPageRequest,
    ) -> Result<BacklinkPage, LinkIndexError> {
        self.0.set(self.0.get() + 1);
        assert!(request.limit() <= 500);
        Ok(BacklinkPage::new(
            (0..2)
                .map(|n| {
                    Backlink::new(
                        doc("source"),
                        target.clone(),
                        SourceRange::new(n, n + 1).unwrap(),
                    )
                })
                .collect(),
            None,
        ))
    }
}
