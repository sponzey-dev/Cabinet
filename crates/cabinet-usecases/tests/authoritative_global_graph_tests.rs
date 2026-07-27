use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
};
use cabinet_domain::graph::{
    GraphEdge, GraphEdgeKind, GraphNode, GraphProjectionStatus, KnowledgeGraph,
};
use cabinet_domain::version::{CurrentDocumentSnapshot, VersionId};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
};
use cabinet_ports::document_existence::{DocumentExistenceError, DocumentExistenceReader};
use cabinet_ports::document_repository::{CurrentDocumentPage, CurrentDocumentRecord};
use cabinet_ports::graph_projection::{GraphProjectionRecord, WorkspaceGraphProjectionPage};
use cabinet_ports::workspace_graph_snapshot::{
    WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError, WorkspaceGraphSnapshotPort,
    WorkspaceGraphSnapshotValidity,
};
use cabinet_usecases::authoritative_global_graph::{
    GetAuthoritativeGlobalGraphError, GetAuthoritativeGlobalGraphInput,
    GetAuthoritativeGlobalGraphUsecase,
};

#[test]
fn authoritative_graph_advances_catalogs_independently_and_completes_after_verify() {
    let port = FakeSnapshotPort::new(
        pages([
            ("start", vec![current_record("doc-a")], Some("doc-a")),
            ("doc-a", vec![current_record("doc-b")], None),
        ]),
        pages([("start", vec![], None)]),
        WorkspaceGraphSnapshotValidity::Current,
    );
    let usecase = GetAuthoritativeGlobalGraphUsecase::new();
    let first = usecase
        .execute(input(None), &port, &MatchingPointer, &AllDocumentsExist)
        .unwrap();
    assert!(!first.complete());
    assert_eq!(first.nodes().len(), 1);
    let continuation = first.continuation().cloned().unwrap();
    assert_eq!(continuation.document_cursor(), Some("doc-a"));
    assert_eq!(continuation.relation_cursor(), None);

    let second = usecase
        .execute(
            input(Some(continuation)),
            &port,
            &MatchingPointer,
            &AllDocumentsExist,
        )
        .unwrap();
    assert!(second.complete());
    assert_eq!(second.source_revision(), "workspace-revision-1");
    assert_eq!(
        port.calls(),
        vec![
            "open",
            "documents:start",
            "relations:start",
            "documents:doc-a",
            "verify",
        ]
    );
}

#[test]
fn authoritative_graph_rejects_expired_snapshot_instead_of_returning_complete() {
    let port = FakeSnapshotPort::new(
        pages([("start", vec![], None)]),
        pages([("start", vec![], None)]),
        WorkspaceGraphSnapshotValidity::Expired,
    );
    assert_eq!(
        GetAuthoritativeGlobalGraphUsecase::new().execute(
            input(None),
            &port,
            &MatchingPointer,
            &AllDocumentsExist,
        ),
        Err(GetAuthoritativeGlobalGraphError::SnapshotChanged)
    );
}

#[test]
fn authoritative_graph_deduplicates_current_and_projection_nodes_with_stable_edges() {
    let projection = relation_record("doc-a", "doc-b", "edge-a-b");
    let port = FakeSnapshotPort::new(
        pages([(
            "start",
            vec![current_record("doc-a"), current_record("doc-b")],
            None,
        )]),
        pages([("start", vec![projection], None)]),
        WorkspaceGraphSnapshotValidity::Current,
    );
    let output = GetAuthoritativeGlobalGraphUsecase::new()
        .execute(input(None), &port, &MatchingPointer, &AllDocumentsExist)
        .unwrap();

    assert!(output.complete());
    assert_eq!(
        output.nodes().iter().map(GraphNode::id).collect::<Vec<_>>(),
        vec!["doc-a", "doc-b"]
    );
    assert_eq!(
        output.edges().iter().map(GraphEdge::id).collect::<Vec<_>>(),
        vec!["edge-a-b"]
    );
}

#[test]
fn authoritative_graph_filters_optional_nodes_without_leaving_dangling_edges() {
    let center = DocumentId::new("doc-a").unwrap();
    let attachment = GraphNode::new_attachment(&"a".repeat(64)).unwrap();
    let projection = GraphProjectionRecord::new_with_revision(
        KnowledgeGraph::new_with_center(
            center.clone(),
            vec![GraphNode::new_document(center), attachment.clone()],
            vec![
                GraphEdge::new(
                    "asset-edge",
                    "doc-a".into(),
                    attachment.id().into(),
                    GraphEdgeKind::AttachmentReference,
                )
                .unwrap(),
            ],
            GraphProjectionStatus::Clean,
        )
        .unwrap(),
        "v1",
    )
    .unwrap();
    let port = FakeSnapshotPort::new(
        pages([("start", vec![current_record("doc-a")], None)]),
        pages([("start", vec![projection], None)]),
        WorkspaceGraphSnapshotValidity::Current,
    );
    let output = GetAuthoritativeGlobalGraphUsecase::new()
        .execute(
            GetAuthoritativeGlobalGraphInput::new_with_filters(
                "workspace-1",
                None,
                false,
                false,
                true,
                true,
                10,
                10,
                100,
                100,
            ),
            &port,
            &MatchingPointer,
            &AllDocumentsExist,
        )
        .unwrap();

    assert_eq!(
        output.nodes().iter().map(GraphNode::id).collect::<Vec<_>>(),
        vec!["doc-a"]
    );
    assert!(output.edges().is_empty());
}

#[test]
fn authoritative_graph_hides_only_isolated_documents_when_orphans_are_disabled() {
    let port = FakeSnapshotPort::new(
        pages([(
            "start",
            vec![
                current_record("doc-a"),
                current_record("doc-b"),
                current_record("doc-orphan"),
            ],
            None,
        )]),
        pages([(
            "start",
            vec![relation_record("doc-a", "doc-b", "edge-a-b")],
            None,
        )]),
        WorkspaceGraphSnapshotValidity::Current,
    );

    let output = GetAuthoritativeGlobalGraphUsecase::new()
        .execute(
            GetAuthoritativeGlobalGraphInput::new_with_filters(
                "workspace-1",
                None,
                true,
                true,
                false,
                true,
                10,
                10,
                100,
                100,
            ),
            &port,
            &MatchingPointer,
            &AllDocumentsExist,
        )
        .unwrap();

    assert_eq!(
        output.nodes().iter().map(GraphNode::id).collect::<Vec<_>>(),
        vec!["doc-a", "doc-b"]
    );
    assert_eq!(output.candidate_count(), 3);
    assert_eq!(output.filtered_count(), 1);
}

#[test]
fn authoritative_graph_existing_only_rejects_deleted_projection_documents_and_unresolved_nodes() {
    let center = DocumentId::new("doc-current").unwrap();
    let deleted = DocumentId::new("doc-deleted").unwrap();
    let unresolved = GraphNode::new_unresolved("missing-title").unwrap();
    let projection = GraphProjectionRecord::new_with_revision(
        KnowledgeGraph::new_with_center(
            center.clone(),
            vec![
                GraphNode::new_document(center.clone()),
                GraphNode::new_document(deleted),
                unresolved.clone(),
            ],
            vec![
                GraphEdge::new(
                    "deleted-edge",
                    center.as_str().into(),
                    "doc-deleted".into(),
                    GraphEdgeKind::DocumentLink,
                )
                .unwrap(),
                GraphEdge::new(
                    "unresolved-edge",
                    center.as_str().into(),
                    unresolved.id().into(),
                    GraphEdgeKind::DocumentLink,
                )
                .unwrap(),
            ],
            GraphProjectionStatus::Clean,
        )
        .unwrap(),
        "v1",
    )
    .unwrap();
    let port = FakeSnapshotPort::new(
        pages([("start", vec![current_record("doc-current")], None)]),
        pages([("start", vec![projection], None)]),
        WorkspaceGraphSnapshotValidity::Current,
    );

    let output = GetAuthoritativeGlobalGraphUsecase::new()
        .execute(
            GetAuthoritativeGlobalGraphInput::new_with_filters(
                "workspace-1",
                None,
                true,
                true,
                true,
                true,
                10,
                10,
                100,
                100,
            ),
            &port,
            &MatchingPointer,
            &ExistingDocuments::only(["doc-current"]),
        )
        .unwrap();

    assert_eq!(
        output.nodes().iter().map(GraphNode::id).collect::<Vec<_>>(),
        vec!["doc-current"]
    );
    assert!(output.edges().is_empty());
    assert_eq!(output.candidate_count(), 3);
    assert_eq!(output.filtered_count(), 2);
}

#[test]
fn authoritative_global_graph_page_p95_stays_below_300ms_for_1000_documents() {
    let documents = (0..1_000)
        .map(|index| current_record(&format!("doc-{index:04}")))
        .collect::<Vec<_>>();
    let mut document_pages = BTreeMap::new();
    document_pages.insert("start".to_string(), (documents, None));
    let port = FakeSnapshotPort::new(
        document_pages,
        pages([("start", vec![], None)]),
        WorkspaceGraphSnapshotValidity::Current,
    );
    let usecase = GetAuthoritativeGlobalGraphUsecase::new();
    let benchmark_input = GetAuthoritativeGlobalGraphInput::new_with_filters(
        "workspace-1",
        None,
        true,
        true,
        true,
        true,
        1_000,
        1,
        2_000,
        2_000,
    );
    let mut samples = Vec::with_capacity(50);

    for _ in 0..50 {
        let started = Instant::now();
        let output = usecase
            .execute(
                benchmark_input.clone(),
                &port,
                &MatchingPointer,
                &AllDocumentsExist,
            )
            .unwrap();
        samples.push(started.elapsed());
        assert!(output.complete());
        assert_eq!(output.nodes().len(), 1_000);
    }

    samples.sort_unstable();
    let p95 = samples[47];
    println!(
        "authoritative_global_graph_documents=1000 page_size=1000 samples=50 p95_ms={:.3}",
        p95.as_secs_f64() * 1_000.0
    );
    assert!(
        p95 < Duration::from_millis(300),
        "authoritative global graph p95 {p95:?} exceeded 300ms"
    );
}

fn input(
    continuation: Option<cabinet_usecases::authoritative_global_graph::GlobalGraphContinuation>,
) -> GetAuthoritativeGlobalGraphInput {
    GetAuthoritativeGlobalGraphInput::new_with_filters(
        "workspace-1",
        continuation,
        true,
        true,
        true,
        true,
        10,
        10,
        100,
        100,
    )
}

type PageMap<T> = BTreeMap<String, (Vec<T>, Option<String>)>;

fn pages<T, const N: usize>(entries: [(&str, Vec<T>, Option<&str>); N]) -> PageMap<T> {
    entries
        .into_iter()
        .map(|(cursor, records, next)| (cursor.to_string(), (records, next.map(str::to_string))))
        .collect()
}

struct FakeSnapshotPort {
    documents: PageMap<CurrentDocumentRecord>,
    relations: PageMap<GraphProjectionRecord>,
    validity: WorkspaceGraphSnapshotValidity,
    calls: RefCell<Vec<String>>,
}

impl FakeSnapshotPort {
    fn new(
        documents: PageMap<CurrentDocumentRecord>,
        relations: PageMap<GraphProjectionRecord>,
        validity: WorkspaceGraphSnapshotValidity,
    ) -> Self {
        Self {
            documents,
            relations,
            validity,
            calls: RefCell::new(vec![]),
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl WorkspaceGraphSnapshotPort for FakeSnapshotPort {
    fn open_snapshot(
        &self,
        _: &WorkspaceId,
    ) -> Result<WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError> {
        self.calls.borrow_mut().push("open".into());
        WorkspaceGraphSnapshot::new("workspace-revision-1", "snapshot-1")
    }

    fn list_current_documents(
        &self,
        _: &WorkspaceId,
        _: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        _: usize,
    ) -> Result<CurrentDocumentPage, WorkspaceGraphSnapshotError> {
        let key = cursor.unwrap_or("start");
        self.calls.borrow_mut().push(format!("documents:{key}"));
        let (records, next) = self.documents.get(key).unwrap();
        Ok(CurrentDocumentPage::new(records.clone(), next.clone()))
    }

    fn list_graph_projections(
        &self,
        _: &WorkspaceId,
        _: &WorkspaceGraphSnapshot,
        cursor: Option<&str>,
        _: usize,
    ) -> Result<WorkspaceGraphProjectionPage, WorkspaceGraphSnapshotError> {
        let key = cursor.unwrap_or("start");
        self.calls.borrow_mut().push(format!("relations:{key}"));
        let (records, next) = self.relations.get(key).unwrap();
        Ok(WorkspaceGraphProjectionPage::new(
            records.clone(),
            next.clone(),
        ))
    }

    fn verify_snapshot(
        &self,
        _: &WorkspaceId,
        _: &WorkspaceGraphSnapshot,
    ) -> Result<WorkspaceGraphSnapshotValidity, WorkspaceGraphSnapshotError> {
        self.calls.borrow_mut().push("verify".into());
        Ok(self.validity)
    }
}

struct MatchingPointer;

impl CurrentDocumentVersionPointerPort for MatchingPointer {
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(Some(VersionId::new("v1").unwrap()))
    }

    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&VersionId>,
        _: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        unreachable!("read-only query fake")
    }
}

struct AllDocumentsExist;

impl DocumentExistenceReader for AllDocumentsExist {
    fn exists(&self, _: &WorkspaceId, _: &DocumentId) -> Result<bool, DocumentExistenceError> {
        Ok(true)
    }
}

struct ExistingDocuments {
    ids: std::collections::BTreeSet<String>,
}

impl ExistingDocuments {
    fn only<const N: usize>(ids: [&str; N]) -> Self {
        Self {
            ids: ids.into_iter().map(str::to_string).collect(),
        }
    }
}

impl DocumentExistenceReader for ExistingDocuments {
    fn exists(
        &self,
        _: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<bool, DocumentExistenceError> {
        Ok(self.ids.contains(document.as_str()))
    }
}

fn current_record(id: &str) -> CurrentDocumentRecord {
    let document_id = DocumentId::new(id).unwrap();
    CurrentDocumentRecord::new(
        DocumentMetadata::new(
            document_id.clone(),
            DocumentTitle::new(id).unwrap(),
            DocumentPath::new(&format!("notes/{id}.md")).unwrap(),
        )
        .unwrap(),
        CurrentDocumentSnapshot::new(
            document_id,
            DocumentBody::new("# title", DocumentBodyPolicy::new(1024).unwrap()).unwrap(),
        ),
    )
    .unwrap()
}

fn relation_record(center: &str, target: &str, edge_id: &str) -> GraphProjectionRecord {
    let center_id = DocumentId::new(center).unwrap();
    let target_id = DocumentId::new(target).unwrap();
    GraphProjectionRecord::new_with_revision(
        KnowledgeGraph::new_with_center(
            center_id.clone(),
            vec![
                GraphNode::new_document(center_id),
                GraphNode::new_document(target_id),
            ],
            vec![
                GraphEdge::new(
                    edge_id,
                    center.to_string(),
                    target.to_string(),
                    GraphEdgeKind::DocumentLink,
                )
                .unwrap(),
            ],
            GraphProjectionStatus::Clean,
        )
        .unwrap(),
        "v1",
    )
    .unwrap()
}
