use std::collections::{BTreeMap, BTreeSet};

use cabinet_domain::graph::{GraphEdge, GraphNode, GraphNodeKind, GraphProjectionStatus};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::current_document_version::{
    CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
};
use cabinet_ports::document_existence::{DocumentExistenceError, DocumentExistenceReader};
use cabinet_ports::workspace_graph_snapshot::{
    WorkspaceGraphSnapshot, WorkspaceGraphSnapshotError, WorkspaceGraphSnapshotPort,
    WorkspaceGraphSnapshotValidity,
};

use crate::global_graph_session::{
    GlobalGraphCatalog, GlobalGraphSession, GlobalGraphSessionError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAuthoritativeGlobalGraphInput {
    workspace_id: String,
    continuation: Option<GlobalGraphContinuation>,
    include_unresolved: bool,
    include_assets: bool,
    show_orphans: bool,
    existing_documents_only: bool,
    document_page_limit: usize,
    relation_page_limit: usize,
    node_limit: usize,
    edge_limit: usize,
}

impl GetAuthoritativeGlobalGraphInput {
    pub fn new(
        workspace_id: &str,
        continuation: Option<GlobalGraphContinuation>,
        include_unresolved: bool,
        include_assets: bool,
        document_page_limit: usize,
        relation_page_limit: usize,
        node_limit: usize,
        edge_limit: usize,
    ) -> Self {
        Self::new_with_filters(
            workspace_id,
            continuation,
            include_unresolved,
            include_assets,
            true,
            false,
            document_page_limit,
            relation_page_limit,
            node_limit,
            edge_limit,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_filters(
        workspace_id: &str,
        continuation: Option<GlobalGraphContinuation>,
        include_unresolved: bool,
        include_assets: bool,
        show_orphans: bool,
        existing_documents_only: bool,
        document_page_limit: usize,
        relation_page_limit: usize,
        node_limit: usize,
        edge_limit: usize,
    ) -> Self {
        Self {
            workspace_id: workspace_id.to_string(),
            continuation,
            include_unresolved,
            include_assets,
            show_orphans,
            existing_documents_only,
            document_page_limit,
            relation_page_limit,
            node_limit,
            edge_limit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalGraphContinuation {
    workspace_id: String,
    snapshot: WorkspaceGraphSnapshot,
    session: GlobalGraphSession,
}

impl GlobalGraphContinuation {
    pub fn restore(
        state: GlobalGraphContinuationState,
    ) -> Result<Self, GetAuthoritativeGlobalGraphError> {
        WorkspaceId::new(&state.workspace_id)
            .map_err(|_| GetAuthoritativeGlobalGraphError::InvalidInput)?;
        let snapshot =
            WorkspaceGraphSnapshot::new(&state.source_revision, &state.snapshot_identity)
                .map_err(map_snapshot_error)?;
        let session = GlobalGraphSession::resume(
            &state.source_revision,
            state.document_cursor.as_deref(),
            state.relation_cursor.as_deref(),
            state.documents_exhausted,
            state.relations_exhausted,
        )
        .map_err(map_session_error)?;
        Ok(Self {
            workspace_id: state.workspace_id,
            snapshot,
            session,
        })
    }

    pub fn export_state(&self) -> GlobalGraphContinuationState {
        GlobalGraphContinuationState {
            workspace_id: self.workspace_id.clone(),
            source_revision: self.snapshot.source_revision().to_string(),
            snapshot_identity: self.snapshot.identity().to_string(),
            document_cursor: self.session.document_cursor().map(str::to_string),
            relation_cursor: self.session.relation_cursor().map(str::to_string),
            documents_exhausted: self.session.documents_exhausted(),
            relations_exhausted: self.session.relations_exhausted(),
        }
    }

    pub fn document_cursor(&self) -> Option<&str> {
        self.session.document_cursor()
    }

    pub fn relation_cursor(&self) -> Option<&str> {
        self.session.relation_cursor()
    }

    pub fn source_revision(&self) -> &str {
        self.snapshot.source_revision()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalGraphContinuationState {
    workspace_id: String,
    source_revision: String,
    snapshot_identity: String,
    document_cursor: Option<String>,
    relation_cursor: Option<String>,
    documents_exhausted: bool,
    relations_exhausted: bool,
}

impl GlobalGraphContinuationState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        workspace_id: &str,
        source_revision: &str,
        snapshot_identity: &str,
        document_cursor: Option<&str>,
        relation_cursor: Option<&str>,
        documents_exhausted: bool,
        relations_exhausted: bool,
    ) -> Result<Self, GetAuthoritativeGlobalGraphError> {
        let state = Self {
            workspace_id: workspace_id.to_string(),
            source_revision: source_revision.to_string(),
            snapshot_identity: snapshot_identity.to_string(),
            document_cursor: document_cursor.map(str::to_string),
            relation_cursor: relation_cursor.map(str::to_string),
            documents_exhausted,
            relations_exhausted,
        };
        GlobalGraphContinuation::restore(state.clone())?;
        Ok(state)
    }

    pub fn workspace_id(&self) -> &str {
        &self.workspace_id
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }

    pub fn snapshot_identity(&self) -> &str {
        &self.snapshot_identity
    }

    pub fn document_cursor(&self) -> Option<&str> {
        self.document_cursor.as_deref()
    }

    pub fn relation_cursor(&self) -> Option<&str> {
        self.relation_cursor.as_deref()
    }

    pub const fn documents_exhausted(&self) -> bool {
        self.documents_exhausted
    }

    pub const fn relations_exhausted(&self) -> bool {
        self.relations_exhausted
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAuthoritativeGlobalGraphOutput {
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
    status: GraphProjectionStatus,
    candidate_count: usize,
    filtered_count: usize,
    source_revision: String,
    complete: bool,
    continuation: Option<GlobalGraphContinuation>,
}

impl GetAuthoritativeGlobalGraphOutput {
    pub fn nodes(&self) -> &[GraphNode] {
        &self.nodes
    }

    pub fn edges(&self) -> &[GraphEdge] {
        &self.edges
    }

    pub const fn status(&self) -> GraphProjectionStatus {
        self.status
    }

    pub const fn candidate_count(&self) -> usize {
        self.candidate_count
    }

    pub const fn filtered_count(&self) -> usize {
        self.filtered_count
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }

    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub const fn continuation(&self) -> Option<&GlobalGraphContinuation> {
        self.continuation.as_ref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetAuthoritativeGlobalGraphError {
    InvalidInput,
    SnapshotUnavailable,
    SnapshotChanged,
    CorruptedProjection,
    CapacityExceeded,
}

impl GetAuthoritativeGlobalGraphError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "authoritative_global_graph.invalid_input",
            Self::SnapshotUnavailable => "authoritative_global_graph.snapshot_unavailable",
            Self::SnapshotChanged => "authoritative_global_graph.snapshot_changed",
            Self::CorruptedProjection => "authoritative_global_graph.corrupted_projection",
            Self::CapacityExceeded => "authoritative_global_graph.capacity_exceeded",
        }
    }
}

pub struct GetAuthoritativeGlobalGraphUsecase;

impl GetAuthoritativeGlobalGraphUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: GetAuthoritativeGlobalGraphInput,
        snapshots: &impl WorkspaceGraphSnapshotPort,
        current_versions: &impl CurrentDocumentVersionPointerPort,
        current_documents: &impl DocumentExistenceReader,
    ) -> Result<GetAuthoritativeGlobalGraphOutput, GetAuthoritativeGlobalGraphError> {
        let workspace = WorkspaceId::new(&input.workspace_id)
            .map_err(|_| GetAuthoritativeGlobalGraphError::InvalidInput)?;
        validate_limits(&input)?;
        let (snapshot, mut session) = match input.continuation {
            Some(continuation) => {
                if continuation.workspace_id != input.workspace_id {
                    return Err(GetAuthoritativeGlobalGraphError::InvalidInput);
                }
                (continuation.snapshot, continuation.session)
            }
            None => {
                let snapshot = snapshots
                    .open_snapshot(&workspace)
                    .map_err(map_snapshot_error)?;
                let session = GlobalGraphSession::start(snapshot.source_revision())
                    .map_err(map_session_error)?;
                (snapshot, session)
            }
        };

        let mut nodes = BTreeMap::<String, GraphNode>::new();
        let mut candidate_node_ids = BTreeSet::<String>::new();
        let mut listed_current_document_ids = BTreeSet::<String>::new();
        let mut candidate_edges = BTreeMap::<String, GraphEdge>::new();
        let mut status = GraphProjectionStatus::Clean;

        if !session.documents_exhausted() {
            let page = snapshots
                .list_current_documents(
                    &workspace,
                    &snapshot,
                    session.document_cursor(),
                    input.document_page_limit,
                )
                .map_err(map_snapshot_error)?;
            for record in page.records() {
                candidate_node_ids.insert(record.document_id().as_str().to_string());
                listed_current_document_ids.insert(record.document_id().as_str().to_string());
                nodes
                    .entry(record.document_id().as_str().to_string())
                    .or_insert_with(|| GraphNode::new_document(record.document_id().clone()));
            }
            session = session
                .apply_page(
                    GlobalGraphCatalog::Documents,
                    snapshot.source_revision(),
                    page.next_cursor(),
                )
                .map_err(map_session_error)?;
        }

        if !session.relations_exhausted() {
            let page = snapshots
                .list_graph_projections(
                    &workspace,
                    &snapshot,
                    session.relation_cursor(),
                    input.relation_page_limit,
                )
                .map_err(map_snapshot_error)?;
            for record in page.records() {
                if record.graph().status() != GraphProjectionStatus::Clean {
                    status = GraphProjectionStatus::Degraded;
                }
                let current = current_versions
                    .load_current_version(&workspace, record.graph().center_document_id())
                    .map_err(map_pointer_error)?;
                if current
                    .as_ref()
                    .is_none_or(|version| version.as_str() != record.freshness_revision())
                {
                    status = GraphProjectionStatus::Degraded;
                }
                for node in record.graph().nodes() {
                    candidate_node_ids.insert(node.id().to_string());
                    if is_visible_node(
                        node,
                        input.include_unresolved,
                        input.include_assets,
                        input.existing_documents_only,
                        &workspace,
                        &listed_current_document_ids,
                        current_documents,
                    )? {
                        nodes
                            .entry(node.id().to_string())
                            .or_insert_with(|| node.clone());
                    }
                }
                for edge in record.graph().edges() {
                    candidate_edges
                        .entry(edge.id().to_string())
                        .or_insert_with(|| edge.clone());
                }
            }
            session = session
                .apply_page(
                    GlobalGraphCatalog::Relations,
                    snapshot.source_revision(),
                    page.next_cursor(),
                )
                .map_err(map_session_error)?;
        }

        let mut edges = candidate_edges
            .into_iter()
            .filter(|(_, edge)| {
                nodes.contains_key(edge.source_id()) && nodes.contains_key(edge.target_id())
            })
            .collect::<BTreeMap<_, _>>();
        if !input.show_orphans {
            let connected = edges
                .values()
                .flat_map(|edge| [edge.source_id(), edge.target_id()])
                .collect::<BTreeSet<_>>();
            nodes.retain(|id, node| {
                node.kind() != GraphNodeKind::Document || connected.contains(id.as_str())
            });
            edges.retain(|_, edge| {
                nodes.contains_key(edge.source_id()) && nodes.contains_key(edge.target_id())
            });
        }
        if nodes.len() > input.node_limit || edges.len() > input.edge_limit {
            return Err(GetAuthoritativeGlobalGraphError::CapacityExceeded);
        }

        let complete = session.documents_exhausted() && session.relations_exhausted();
        if complete {
            match snapshots
                .verify_snapshot(&workspace, &snapshot)
                .map_err(map_snapshot_error)?
            {
                WorkspaceGraphSnapshotValidity::Current => {
                    session
                        .complete(snapshot.source_revision())
                        .map_err(map_session_error)?;
                }
                WorkspaceGraphSnapshotValidity::Expired => {
                    return Err(GetAuthoritativeGlobalGraphError::SnapshotChanged);
                }
            }
        }
        let candidate_count = candidate_node_ids.len();
        let filtered_count = candidate_count.saturating_sub(nodes.len());
        Ok(GetAuthoritativeGlobalGraphOutput {
            nodes: nodes.into_values().collect(),
            edges: edges.into_values().collect(),
            status,
            candidate_count,
            filtered_count,
            source_revision: snapshot.source_revision().to_string(),
            complete,
            continuation: (!complete).then_some(GlobalGraphContinuation {
                workspace_id: input.workspace_id,
                snapshot,
                session,
            }),
        })
    }
}

fn validate_limits(
    input: &GetAuthoritativeGlobalGraphInput,
) -> Result<(), GetAuthoritativeGlobalGraphError> {
    if input.document_page_limit == 0
        || input.relation_page_limit == 0
        || input.node_limit == 0
        || input.edge_limit == 0
    {
        return Err(GetAuthoritativeGlobalGraphError::InvalidInput);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn is_visible_node(
    node: &GraphNode,
    include_unresolved: bool,
    include_assets: bool,
    existing_documents_only: bool,
    workspace: &WorkspaceId,
    listed_current_document_ids: &BTreeSet<String>,
    current_documents: &impl DocumentExistenceReader,
) -> Result<bool, GetAuthoritativeGlobalGraphError> {
    match node.kind() {
        GraphNodeKind::UnresolvedLink => Ok(include_unresolved && !existing_documents_only),
        GraphNodeKind::Attachment => Ok(include_assets),
        GraphNodeKind::ExternalLink => Ok(true),
        GraphNodeKind::Document if !existing_documents_only => Ok(true),
        GraphNodeKind::Document => {
            if listed_current_document_ids.contains(node.id()) {
                return Ok(true);
            }
            current_documents
                .exists(
                    workspace,
                    node.document_id()
                        .ok_or(GetAuthoritativeGlobalGraphError::CorruptedProjection)?,
                )
                .map_err(map_existence_error)
        }
    }
}

fn map_snapshot_error(error: WorkspaceGraphSnapshotError) -> GetAuthoritativeGlobalGraphError {
    match error {
        WorkspaceGraphSnapshotError::InvalidInput => GetAuthoritativeGlobalGraphError::InvalidInput,
        WorkspaceGraphSnapshotError::StorageUnavailable => {
            GetAuthoritativeGlobalGraphError::SnapshotUnavailable
        }
        WorkspaceGraphSnapshotError::SnapshotExpired => {
            GetAuthoritativeGlobalGraphError::SnapshotChanged
        }
        WorkspaceGraphSnapshotError::CorruptedSnapshot => {
            GetAuthoritativeGlobalGraphError::CorruptedProjection
        }
    }
}

fn map_session_error(error: GlobalGraphSessionError) -> GetAuthoritativeGlobalGraphError {
    match error {
        GlobalGraphSessionError::InvalidInput => GetAuthoritativeGlobalGraphError::InvalidInput,
        GlobalGraphSessionError::RevisionChanged => {
            GetAuthoritativeGlobalGraphError::SnapshotChanged
        }
        GlobalGraphSessionError::CatalogIncomplete
        | GlobalGraphSessionError::CatalogAlreadyExhausted => {
            GetAuthoritativeGlobalGraphError::CorruptedProjection
        }
    }
}

fn map_pointer_error(
    error: CurrentDocumentVersionPointerError,
) -> GetAuthoritativeGlobalGraphError {
    match error {
        CurrentDocumentVersionPointerError::StorageUnavailable => {
            GetAuthoritativeGlobalGraphError::SnapshotUnavailable
        }
        CurrentDocumentVersionPointerError::Conflict
        | CurrentDocumentVersionPointerError::CorruptedPointer => {
            GetAuthoritativeGlobalGraphError::CorruptedProjection
        }
    }
}

fn map_existence_error(error: DocumentExistenceError) -> GetAuthoritativeGlobalGraphError {
    match error {
        DocumentExistenceError::StorageUnavailable => {
            GetAuthoritativeGlobalGraphError::SnapshotUnavailable
        }
        DocumentExistenceError::CorruptedRecord => {
            GetAuthoritativeGlobalGraphError::CorruptedProjection
        }
    }
}
