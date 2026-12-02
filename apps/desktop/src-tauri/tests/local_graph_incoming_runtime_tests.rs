use cabinet_adapters::{
    durable_local_graph_projection::DurableLocalGraphProjectionStore,
    durable_local_link_index::DurableLocalLinkIndex,
    local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT,
    local_current_document_version_pointer::LocalCurrentDocumentVersionPointer,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_desktop_shell::{
    DesktopKnowledgeGraphRuntime, DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto,
};
use cabinet_domain::{
    document::{
        DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
    },
    graph::{GraphEdge, GraphEdgeKind, GraphNode, GraphProjectionStatus, KnowledgeGraph},
    link::{Backlink, SourceRange},
    version::{CurrentDocumentSnapshot, VersionId},
    workspace::WorkspaceId,
};
use cabinet_ports::{
    current_document_version::CurrentDocumentVersionPointerPort,
    document_repository::{CurrentDocumentRecord, DocumentRepository},
    graph_projection::{GraphProjectionRecord, GraphProjectionStore},
    link_index::{LinkIndex, LinkProjectionRecord},
};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn target_local_graph_includes_incoming_current_source_without_mutating_its_own_projection() {
    let root = Root::new();
    seed(&root.0);
    let before = fs::read(target_projection_path(&root.0)).unwrap();
    let runtime = DesktopKnowledgeGraphRuntime::new(root.0.clone());
    for direction in ["incoming", "both"] {
        let response = runtime.execute(request(direction));
        assert!(response.ok, "{response:?}");
        let data = response.data.unwrap();
        assert_eq!(data.nodes.len(), 2, "incoming source must be visible");
        assert_eq!(
            data.edges.len(),
            2,
            "both canonical link occurrences must retain direction"
        );
        assert!(
            data.edges
                .iter()
                .all(|e| e.source_id == "source" && e.target_id == "target")
        );
        assert!(
            data.nodes
                .iter()
                .any(|n| n.id == "source" && n.label == "출처" && n.can_navigate)
        );
    }
    let outgoing = runtime.execute(request("outgoing")).data.unwrap();
    assert_eq!(outgoing.nodes.len(), 1);
    assert!(outgoing.edges.is_empty());
    assert_eq!(
        fs::read(target_projection_path(&root.0)).unwrap(),
        before,
        "query must not rewrite target projection"
    );
}

#[test]
fn incoming_local_graph_excludes_deleted_or_stale_source_and_retains_noncolliding_edge_ids() {
    let root = Root::new();
    seed(&root.0);
    let runtime = DesktopKnowledgeGraphRuntime::new(root.0.clone());
    assert_eq!(
        runtime
            .execute(request("incoming"))
            .data
            .unwrap()
            .edges
            .len(),
        2
    );
    let mut documents = LocalDocumentRepository::new(root.0.join("authoring-current"));
    documents
        .delete_current(&workspace(), &doc("source"))
        .unwrap();
    assert!(
        runtime
            .execute(request("incoming"))
            .data
            .unwrap()
            .edges
            .is_empty()
    );
    seed_document(&root.0, "source", "# 현재 출처\n");
    LocalCurrentDocumentVersionPointer::new(root.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(
            &workspace(),
            &doc("source"),
            Some(&VersionId::new("source-v1").unwrap()),
            VersionId::new("source-v2").unwrap(),
        )
        .unwrap();
    assert!(
        runtime
            .execute(request("incoming"))
            .data
            .unwrap()
            .edges
            .is_empty(),
        "stale source graph must not be revived by leftover links"
    );
    seed_graph(
        &root.0,
        "source",
        "source-v2",
        vec![
            edge("link-0", "source", "target"),
            edge("link-1", "source", "target"),
        ],
    );
    seed_graph(
        &root.0,
        "target",
        "target-v1",
        vec![edge("link-0", "target", "source")],
    );
    let both = runtime.execute(request("both")).data.unwrap();
    assert_eq!(both.edges.len(), 3);
    assert_eq!(
        both.edges
            .iter()
            .map(|e| &e.id)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        3,
        "source-local edge IDs need a namespace when combined"
    );
    assert!(
        both.nodes
            .iter()
            .any(|n| n.id == "source" && n.label == "현재 출처")
    );
}

#[test]
fn native_depth_two_traverses_current_second_hop_without_rewriting_projections() {
    let root = Root::new();
    seed(&root.0);
    for id in ["third", "fourth"] {
        seed_document(&root.0, id, "# 같은 제목\n");
        LocalCurrentDocumentVersionPointer::new(root.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .compare_and_set_current_version(
                &workspace(), &doc(id), None, VersionId::new(&format!("{id}-v1")).unwrap(),
            ).unwrap();
    }
    seed_graph(&root.0, "target", "target-v1", vec![edge("link-0", "target", "source")]);
    seed_graph(&root.0, "source", "source-v1", vec![
        edge("link-0", "source", "target"),
        edge("link-1", "source", "target"),
        edge("link-2", "source", "third"),
    ]);
    seed_graph(&root.0, "third", "third-v1", vec![edge("link-0", "third", "fourth")]);
    let before = fs::read(target_projection_path(&root.0)).unwrap();
    let mut two_hops = request("outgoing");
    if let DesktopLocalCommandPayloadDto::GraphProjection { depth, .. } = &mut two_hops.payload {
        *depth = 2;
    }
    for _ in 0..2 {
        let data = DesktopKnowledgeGraphRuntime::new(root.0.clone()).execute(two_hops.clone()).data.unwrap();
        assert_eq!(data.nodes.iter().map(|n| n.id.as_str()).collect::<std::collections::BTreeSet<_>>(),
            ["source", "target", "third"].into());
        assert_eq!(data.edges.len(), 4);
        assert_eq!(data.edges.iter().map(|e| &e.id).collect::<std::collections::BTreeSet<_>>().len(), 4);
        assert!(data.nodes.iter().any(|n| n.id == "third" && n.label == "같은 제목"));
    }
    assert_eq!(fs::read(target_projection_path(&root.0)).unwrap(), before);
}

fn seed(root: &PathBuf) {
    for (id, body) in [
        ("target", "# 대상\n"),
        ("source", "# 출처\n[[대상]] [[대상]]\n"),
    ] {
        seed_document(root, id, body);
        LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .compare_and_set_current_version(
                &workspace(),
                &doc(id),
                None,
                VersionId::new(&format!("{id}-v1")).unwrap(),
            )
            .unwrap();
    }
    seed_graph(root, "target", "target-v1", vec![]);
    seed_graph(
        root,
        "source",
        "source-v1",
        vec![
            edge("link-0", "source", "target"),
            edge("link-1", "source", "target"),
        ],
    );
    DurableLocalLinkIndex::new(root.clone())
        .replace_document_links(
            &workspace(),
            LinkProjectionRecord::new(
                doc("source"),
                (0..2)
                    .map(|n| {
                        Backlink::new(
                            doc("source"),
                            doc("target"),
                            SourceRange::new(n, n + 1).unwrap(),
                        )
                    })
                    .collect(),
                vec![],
            )
            .unwrap(),
        )
        .unwrap();
}
fn seed_document(root: &PathBuf, id: &str, body: &str) {
    LocalDocumentRepository::new(root.join("authoring-current"))
        .put_current(
            &workspace(),
            CurrentDocumentRecord::new(
                DocumentMetadata::new(
                    doc(id),
                    DocumentTitle::new("old metadata").unwrap(),
                    DocumentPath::new(&format!("notes/{id}.md")).unwrap(),
                )
                .unwrap(),
                CurrentDocumentSnapshot::new(
                    doc(id),
                    DocumentBody::new(body, DocumentBodyPolicy::new(4096).unwrap()).unwrap(),
                ),
            )
            .unwrap(),
        )
        .unwrap();
}
fn seed_graph(root: &PathBuf, center: &str, revision: &str, edges: Vec<GraphEdge>) {
    let mut nodes = vec![GraphNode::new_document(doc(center))];
    for edge in &edges {
        for endpoint in [edge.source_id(), edge.target_id()] {
            if !nodes.iter().any(|node| node.id() == endpoint) {
                nodes.push(GraphNode::new_document(doc(endpoint)));
            }
        }
    }
    DurableLocalGraphProjectionStore::new(root.clone())
        .replace_projection(
            &workspace(),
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
fn request(direction: &str) -> DesktopLocalCommandRequestDto {
    DesktopLocalCommandRequestDto {
        command_name: "get_graph_projection".into(),
        payload: DesktopLocalCommandPayloadDto::GraphProjection {
            workspace_id: "workspace-1".into(),
            document_id: "target".into(),
            depth: 1,
            direction: direction.into(),
            include_unresolved: true,
            include_assets: true,
            node_limit: 100,
            edge_limit: 200,
        },
    }
}
fn doc(id: &str) -> DocumentId {
    DocumentId::new(id).unwrap()
}
fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn edge(id: &str, source: &str, target: &str) -> GraphEdge {
    GraphEdge::new(
        id,
        source.into(),
        target.into(),
        GraphEdgeKind::DocumentLink,
    )
    .unwrap()
}
fn target_projection_path(root: &PathBuf) -> PathBuf {
    root.join("graph-projections")
        .join(hex("workspace-1"))
        .join(format!("{}.snapshot", hex("target")))
}
fn hex(value: &str) -> String {
    value.bytes().map(|b| format!("{b:02x}")).collect()
}
struct Root(PathBuf);
impl Root {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "cabinet-local-incoming-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
