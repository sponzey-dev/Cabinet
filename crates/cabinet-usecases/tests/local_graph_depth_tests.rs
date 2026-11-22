use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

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
    GetLocalKnowledgeGraphError, GetLocalKnowledgeGraphInput, GetLocalKnowledgeGraphOutput,
    GetLocalKnowledgeGraphUsecase, LocalGraphDirection,
};

#[test]
fn depth_two_outgoing_reads_the_next_source_but_never_the_third_hop() {
    let fixture = Fixture::new(&[("a", "b"), ("b", "c"), ("c", "d")]);
    let one = query(&fixture, 1, LocalGraphDirection::Outgoing, 100, 200).unwrap();
    assert_eq!(ids(&one), ["a", "b"]);
    fixture.reads.borrow_mut().clear();
    let two = query(&fixture, 2, LocalGraphDirection::Outgoing, 100, 200).unwrap();
    assert_eq!(ids(&two), ["a", "b", "c"]);
    assert_eq!(two.graph().edges().len(), 2);
    assert_eq!(&*fixture.reads.borrow(), &["a", "b"]);
    assert_eq!(two.candidate_count(), 3);
    assert_eq!(two.filtered_count(), 0);
    assert_eq!(two.graph().status(), GraphProjectionStatus::Clean);
}

#[test]
fn incoming_direction_is_applied_at_each_hop_instead_of_only_at_the_root() {
    let fixture = Fixture::new(&[("b", "a"), ("c", "b"), ("a", "outside")]);
    let output = query(&fixture, 2, LocalGraphDirection::Incoming, 100, 200).unwrap();
    assert_eq!(ids(&output), ["a", "b", "c"]);
    assert_eq!(output.graph().edges().len(), 2);
    assert!(
        output
            .graph()
            .edges()
            .iter()
            .any(|e| e.source_id() == "c" && e.target_id() == "b")
    );
    assert!(!fixture.reads.borrow().iter().any(|id| id == "outside"));
}

#[test]
fn cycles_and_same_source_occurrences_keep_stable_unique_edge_identities() {
    let fixture = Fixture::new(&[("a", "b"), ("a", "b"), ("b", "a"), ("b", "c")]);
    let first = query(&fixture, 2, LocalGraphDirection::Both, 100, 200).unwrap();
    let second = query(&fixture, 2, LocalGraphDirection::Both, 100, 200).unwrap();
    assert_eq!(first, second);
    assert_eq!(ids(&first), ["a", "b", "c"]);
    assert_eq!(first.graph().edges().len(), 4);
    let identities = first
        .graph()
        .edges()
        .iter()
        .map(GraphEdge::id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        identities.len(),
        4,
        "source-local IDs collide across source projections"
    );
}

#[test]
fn deleted_center_and_deleted_endpoint_cannot_be_revived_by_retained_pointers() {
    let mut fixture = Fixture::new(&[("a", "b"), ("b", "c")]);
    fixture.current.remove("b");
    let output = query(&fixture, 2, LocalGraphDirection::Outgoing, 100, 200).unwrap();
    assert_eq!(ids(&output), ["a"]);
    assert!(output.graph().edges().is_empty());
    fixture.current.remove("a");
    assert_eq!(
        query(&fixture, 2, LocalGraphDirection::Both, 100, 200),
        Err(GetLocalKnowledgeGraphError::ProjectionNotFound)
    );
}

#[test]
fn stale_root_and_stale_second_hop_fail_closed_with_an_explicit_degraded_status() {
    let mut fixture = Fixture::new(&[("a", "b"), ("b", "c")]);
    fixture
        .versions
        .insert("b".into(), VersionId::new("b-v2").unwrap());
    let output = query(&fixture, 2, LocalGraphDirection::Outgoing, 100, 200).unwrap();
    assert_eq!(ids(&output), ["a", "b"]);
    assert_eq!(output.graph().status(), GraphProjectionStatus::Degraded);
    fixture
        .versions
        .insert("a".into(), VersionId::new("a-v2").unwrap());
    let output = query(&fixture, 2, LocalGraphDirection::Both, 100, 200).unwrap();
    assert_eq!(ids(&output), ["a"]);
    assert!(output.graph().edges().is_empty());
    assert_eq!(output.graph().status(), GraphProjectionStatus::Degraded);
}

#[test]
fn bounded_traversal_is_deterministic_has_no_dangling_edges_and_reports_backend_counts() {
    let fixture = Fixture::new(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "e")]);
    let output = query(&fixture, 2, LocalGraphDirection::Both, 2, 1).unwrap();
    assert_eq!(ids(&output), ["a", "b"]);
    assert_eq!(output.graph().edges().len(), 1);
    assert_eq!(output.graph().status(), GraphProjectionStatus::Clean);
    assert_eq!(
        output.filtered_count(),
        output.candidate_count() - output.graph().nodes().len()
    );
    assert!(
        fixture.reads.borrow().len() <= 2,
        "bounds must also constrain reads"
    );
    for edge in output.graph().edges() {
        assert!(ids(&output).contains(&edge.source_id()));
        assert!(ids(&output).contains(&edge.target_id()));
    }
}

#[test]
fn projection_only_query_also_honors_depth_instead_of_silently_accepting_it() {
    let fixture = Fixture::new(&[("a", "b"), ("b", "c"), ("c", "d")]);
    let output = GetLocalKnowledgeGraphUsecase::new()
        .execute(input(2, LocalGraphDirection::Outgoing, 100, 200), &fixture)
        .unwrap();
    assert_eq!(ids(&output), ["a", "b", "c"]);
}

#[test]
fn asset_and_unresolved_filters_apply_to_the_second_hop_and_keep_backend_counts() {
    let mut fixture = Fixture::new(&[("a", "b"), ("b", "c")]);
    let previous = fixture.graphs.get("b").unwrap();
    let mut nodes = previous.graph().nodes().to_vec();
    let mut edges = previous.graph().edges().to_vec();
    nodes.push(GraphNode::new_attachment("asset").unwrap());
    nodes.push(GraphNode::new_unresolved("missing").unwrap());
    edges.push(
        GraphEdge::new(
            "asset-edge",
            "b".into(),
            "asset".into(),
            GraphEdgeKind::AttachmentReference,
        )
        .unwrap(),
    );
    edges.push(
        GraphEdge::new(
            "missing-edge",
            "b".into(),
            "missing".into(),
            GraphEdgeKind::DocumentLink,
        )
        .unwrap(),
    );
    fixture.graphs.insert(
        "b".into(),
        GraphProjectionRecord::new_with_revision(
            KnowledgeGraph::new_with_center(doc("b"), nodes, edges, GraphProjectionStatus::Clean)
                .unwrap(),
            "b-v1",
        )
        .unwrap(),
    );
    let hidden = query(&fixture, 2, LocalGraphDirection::Outgoing, 100, 200).unwrap();
    assert_eq!(ids(&hidden), ["a", "b", "c"]);
    assert_eq!(hidden.candidate_count(), 5);
    assert_eq!(hidden.filtered_count(), 2);
    let visible = GetLocalKnowledgeGraphUsecase::new()
        .execute_with_current_incoming(
            GetLocalKnowledgeGraphInput::new(
                "workspace-1",
                "a",
                2,
                LocalGraphDirection::Outgoing,
                true,
                true,
                100,
                200,
            ),
            &fixture,
            &fixture,
            &fixture,
            &fixture,
        )
        .unwrap();
    assert_eq!(ids(&visible), ["a", "b", "c", "asset", "missing"]);
    assert_eq!(visible.graph().edges().len(), 4);
    assert_eq!(visible.filtered_count(), 0);
}

#[test]
fn conflicting_node_kinds_across_neighborhoods_return_a_typed_error() {
    let mut fixture = Fixture::new(&[("a", "b"), ("b", "c")]);
    let previous = fixture.graphs.get("a").unwrap();
    let mut nodes = previous.graph().nodes().to_vec();
    let mut edges = previous.graph().edges().to_vec();
    nodes.push(GraphNode::new_unresolved("c").unwrap());
    edges.push(
        GraphEdge::new(
            "unresolved",
            "a".into(),
            "c".into(),
            GraphEdgeKind::DocumentLink,
        )
        .unwrap(),
    );
    fixture.graphs.insert(
        "a".into(),
        GraphProjectionRecord::new_with_revision(
            KnowledgeGraph::new_with_center(doc("a"), nodes, edges, GraphProjectionStatus::Clean)
                .unwrap(),
            "a-v1",
        )
        .unwrap(),
    );
    let result = GetLocalKnowledgeGraphUsecase::new().execute_with_current_incoming(
        GetLocalKnowledgeGraphInput::new(
            "workspace-1",
            "a",
            2,
            LocalGraphDirection::Both,
            true,
            false,
            100,
            200,
        ),
        &fixture,
        &fixture,
        &fixture,
        &fixture,
    );
    assert_eq!(
        result,
        Err(GetLocalKnowledgeGraphError::CorruptedProjection)
    );
}

#[test]
fn incoming_candidate_budget_is_shared_across_hops_and_reports_unread_relations() {
    let mut relations = vec![("b", "a"); 500];
    relations.push(("c", "b"));
    let fixture = Fixture::new(&relations);
    let output = query(&fixture, 2, LocalGraphDirection::Incoming, 100, 1_000).unwrap();
    assert_eq!(ids(&output), ["a", "b"]);
    assert_eq!(output.graph().edges().len(), 500);
    assert_eq!(output.graph().status(), GraphProjectionStatus::Degraded);
    assert_eq!(&*fixture.backlink_reads.borrow(), &[("a".into(), 500)]);
}

fn input(
    depth: u8,
    direction: LocalGraphDirection,
    nodes: usize,
    edges: usize,
) -> GetLocalKnowledgeGraphInput {
    GetLocalKnowledgeGraphInput::new(
        "workspace-1",
        "a",
        depth,
        direction,
        false,
        false,
        nodes,
        edges,
    )
}
fn query(
    f: &Fixture,
    depth: u8,
    direction: LocalGraphDirection,
    nodes: usize,
    edges: usize,
) -> Result<GetLocalKnowledgeGraphOutput, GetLocalKnowledgeGraphError> {
    GetLocalKnowledgeGraphUsecase::new().execute_with_current_incoming(
        input(depth, direction, nodes, edges),
        f,
        f,
        f,
        f,
    )
}
fn ids(output: &GetLocalKnowledgeGraphOutput) -> Vec<&str> {
    output.graph().nodes().iter().map(GraphNode::id).collect()
}
fn doc(value: &str) -> DocumentId {
    DocumentId::new(value).unwrap()
}

struct Fixture {
    graphs: BTreeMap<String, GraphProjectionRecord>,
    current: BTreeSet<String>,
    versions: BTreeMap<String, VersionId>,
    backlinks: BTreeMap<String, Vec<Backlink>>,
    reads: RefCell<Vec<String>>,
    backlink_reads: RefCell<Vec<(String, usize)>>,
}
impl Fixture {
    fn new(relations: &[(&str, &str)]) -> Self {
        let current = relations
            .iter()
            .flat_map(|(a, b)| [a.to_string(), b.to_string()])
            .chain(["a".into()])
            .collect::<BTreeSet<_>>();
        let mut fixture = Self {
            graphs: BTreeMap::new(),
            versions: current
                .iter()
                .map(|id| (id.clone(), VersionId::new(&format!("{id}-v1")).unwrap()))
                .collect(),
            current,
            backlinks: BTreeMap::new(),
            reads: RefCell::default(),
            backlink_reads: RefCell::default(),
        };
        for center in &fixture.current {
            let mut nodes = vec![GraphNode::new_document(doc(center))];
            let mut edges = Vec::new();
            for (source, target) in relations.iter().filter(|(source, _)| source == center) {
                if !nodes.iter().any(|n| n.id() == *target) {
                    nodes.push(GraphNode::new_document(doc(target)));
                }
                // These occurrence IDs deliberately restart for each source.
                let id = format!("link-{}", edges.len());
                edges.push(
                    GraphEdge::new(
                        &id,
                        source.to_string(),
                        target.to_string(),
                        GraphEdgeKind::DocumentLink,
                    )
                    .unwrap(),
                );
                fixture
                    .backlinks
                    .entry(target.to_string())
                    .or_default()
                    .push(Backlink::new(
                        doc(source),
                        doc(target),
                        SourceRange::new(edges.len(), edges.len() + 1).unwrap(),
                    ));
            }
            fixture.graphs.insert(
                center.clone(),
                GraphProjectionRecord::new_with_revision(
                    KnowledgeGraph::new_with_center(
                        doc(center),
                        nodes,
                        edges,
                        GraphProjectionStatus::Clean,
                    )
                    .unwrap(),
                    &format!("{center}-v1"),
                )
                .unwrap(),
            );
        }
        fixture
    }
}
impl GraphProjectionStore for Fixture {
    fn replace_projection(
        &mut self,
        _: &WorkspaceId,
        _: GraphProjectionRecord,
    ) -> Result<(), GraphProjectionError> {
        panic!("read-only graph query")
    }
    fn get_projection(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
    ) -> Result<Option<GraphProjectionRecord>, GraphProjectionError> {
        self.reads.borrow_mut().push(id.as_str().into());
        Ok(self.graphs.get(id.as_str()).cloned())
    }
}
impl DocumentExistenceReader for Fixture {
    fn exists(&self, _: &WorkspaceId, id: &DocumentId) -> Result<bool, DocumentExistenceError> {
        Ok(self.current.contains(id.as_str()))
    }
}
impl CurrentDocumentVersionPointerPort for Fixture {
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(self.versions.get(id.as_str()).cloned())
    }
    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&VersionId>,
        _: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        panic!("read-only graph query")
    }
}
impl BacklinkPageReader for Fixture {
    fn list_backlinks_page(
        &self,
        _: &WorkspaceId,
        id: &DocumentId,
        request: BacklinkPageRequest,
    ) -> Result<BacklinkPage, LinkIndexError> {
        assert!(request.limit() <= 500);
        self.backlink_reads
            .borrow_mut()
            .push((id.as_str().into(), request.limit()));
        let records = self.backlinks.get(id.as_str()).cloned().unwrap_or_default();
        let start = request.offset().min(records.len());
        let end = start.saturating_add(request.limit()).min(records.len());
        Ok(BacklinkPage::new(
            records[start..end].to_vec(),
            (end < records.len()).then_some(end),
        ))
    }
}
