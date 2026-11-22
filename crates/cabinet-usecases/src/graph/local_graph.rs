use std::collections::{HashMap, HashSet};

use cabinet_domain::{
    document::DocumentId,
    graph::{
        GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, GraphProjectionStatus, KnowledgeGraph,
    },
    workspace::WorkspaceId,
};
use cabinet_ports::{
    current_document_version::CurrentDocumentVersionPointerPort,
    document_existence::DocumentExistenceReader,
    graph_projection::{GraphProjectionRecord, GraphProjectionStore},
    link_index::{BacklinkPageReader, BacklinkPageRequest, MAX_BACKLINK_PAGE_LIMIT},
};

use super::{
    GetLocalKnowledgeGraphError as Error, GetLocalKnowledgeGraphInput as Input,
    GetLocalKnowledgeGraphOutput as Output, LocalGraphDirection,
};

pub(super) fn query_current(
    input: &Input,
    projections: &impl GraphProjectionStore,
    backlinks: &impl BacklinkPageReader,
    documents: &impl DocumentExistenceReader,
    versions: &impl CurrentDocumentVersionPointerPort,
) -> Result<Output, Error> {
    let (workspace, center) = validate(input)?;
    let mut reader = CurrentNeighborhoodReader {
        workspace: &workspace,
        projections,
        backlinks,
        documents,
        versions,
        exists: HashMap::new(),
        records: HashMap::new(),
        incoming_remaining: MAX_BACKLINK_PAGE_LIMIT,
    };
    traverse(input, center, |id| reader.neighborhood(id, input.direction))
}

pub(super) fn query_projections(
    input: &Input,
    projections: &impl GraphProjectionStore,
) -> Result<Output, Error> {
    let (workspace, center) = validate(input)?;
    traverse(input, center, |id| {
        projections
            .get_projection(&workspace, id)
            .map_err(Error::from_projection_error)
    })
}

fn validate(input: &Input) -> Result<(WorkspaceId, DocumentId), Error> {
    if !matches!(input.depth, 1 | 2) || input.node_limit == 0 || input.edge_limit == 0 {
        return Err(Error::InvalidInput);
    }
    Ok((
        WorkspaceId::new(&input.workspace_id).map_err(|_| Error::InvalidInput)?,
        DocumentId::new(&input.center_document_id).map_err(|_| Error::InvalidInput)?,
    ))
}

/// Only admitted document neighbors become the next frontier; no workspace/history scan.
fn traverse(
    input: &Input,
    center: DocumentId,
    mut neighborhood: impl FnMut(&DocumentId) -> Result<Option<GraphProjectionRecord>, Error>,
) -> Result<Output, Error> {
    let mut nodes = vec![GraphNode::new_document(center.clone())];
    let mut retained = HashSet::from([center.as_str().to_string()]);
    let mut candidates = retained.clone();
    let mut visited = HashSet::new();
    let mut edges = Vec::new();
    let mut identities = HashSet::new();
    let mut display_ids = HashMap::new();
    let mut frontier = vec![center.clone()];
    let mut freshness_revision = String::new();
    let mut status = GraphProjectionStatus::Clean;
    for _ in 0..input.depth {
        let mut next = Vec::new();
        for current in frontier {
            if edges.len() >= input.edge_limit {
                break;
            }
            if !visited.insert(current.as_str().to_string()) {
                continue;
            }
            let Some(record) = neighborhood(&current)? else {
                if current == center {
                    return Err(Error::ProjectionNotFound);
                }
                status = GraphProjectionStatus::Degraded;
                continue;
            };
            if record.graph().center_document_id() != &current {
                return Err(Error::CorruptedProjection);
            }
            if current == center {
                freshness_revision = record.freshness_revision().to_string();
                status = record.graph().status();
            } else if record.graph().status() != GraphProjectionStatus::Clean {
                status = GraphProjectionStatus::Degraded;
            }
            candidates.extend(record.graph().nodes().iter().map(|n| n.id().to_string()));
            let allowed = record
                .graph()
                .nodes()
                .iter()
                .filter(|node| match node.kind() {
                    GraphNodeKind::UnresolvedLink => input.include_unresolved,
                    GraphNodeKind::Attachment => input.include_assets,
                    _ => true,
                })
                .map(|node| (node.id(), node))
                .collect::<HashMap<_, _>>();
            for edge in record.graph().edges() {
                let incident = match input.direction {
                    LocalGraphDirection::Incoming => edge.target_id() == current.as_str(),
                    LocalGraphDirection::Outgoing => edge.source_id() == current.as_str(),
                    LocalGraphDirection::Both => {
                        edge.source_id() == current.as_str() || edge.target_id() == current.as_str()
                    }
                };
                if !incident {
                    continue;
                }
                let (Some(source), Some(target)) =
                    (allowed.get(edge.source_id()), allowed.get(edge.target_id()))
                else {
                    continue;
                };
                let identity = (
                    edge.source_id().to_string(),
                    edge.target_id().to_string(),
                    format!("{:?}", edge.kind()),
                    edge.id().to_string(),
                );
                if identities.contains(&identity) {
                    continue;
                }
                if edges.len() >= input.edge_limit {
                    break;
                }
                let missing = [source, target]
                    .into_iter()
                    .map(|n| n.id())
                    .filter(|id| !retained.contains(*id))
                    .collect::<HashSet<_>>();
                if retained.len() + missing.len() > input.node_limit {
                    continue;
                }
                for node in [source, target] {
                    if let Some(existing) = nodes.iter().find(|old| old.id() == node.id())
                        && existing != *node
                    {
                        return Err(Error::CorruptedProjection);
                    }
                    if retained.insert(node.id().to_string()) {
                        nodes.push((*node).clone());
                        if let Some(document) = node.document_id() {
                            next.push(document.clone());
                        }
                    }
                }
                // Keep existing center/Canvas identities. Source-local occurrence IDs need a namespace.
                let id = if edge.source_id() == center.as_str()
                    || edge.kind() == GraphEdgeKind::CanvasRelation
                {
                    edge.id().to_string()
                } else {
                    format!(
                        "incoming:{}:{}:{}",
                        edge.source_id().len(),
                        edge.source_id(),
                        edge.id()
                    )
                };
                if display_ids
                    .insert(id.clone(), identity.clone())
                    .is_some_and(|old| old != identity)
                {
                    return Err(Error::CorruptedProjection);
                }
                identities.insert(identity);
                edges.push(
                    GraphEdge::new(
                        &id,
                        edge.source_id().into(),
                        edge.target_id().into(),
                        edge.kind(),
                    )
                    .map_err(|_| Error::CorruptedProjection)?,
                );
            }
        }
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }
    let graph = KnowledgeGraph::new_with_center(center, nodes, edges, status)
        .map_err(|_| Error::CorruptedProjection)?;
    Ok(Output {
        filtered_count: candidates.len().saturating_sub(graph.nodes().len()),
        candidate_count: candidates.len(),
        graph,
        freshness_revision,
    })
}

struct CurrentNeighborhoodReader<'a> {
    workspace: &'a WorkspaceId,
    projections: &'a dyn GraphProjectionStore,
    backlinks: &'a dyn BacklinkPageReader,
    documents: &'a dyn DocumentExistenceReader,
    versions: &'a dyn CurrentDocumentVersionPointerPort,
    exists: HashMap<String, bool>,
    records: HashMap<String, Option<GraphProjectionRecord>>,
    incoming_remaining: usize,
}

impl CurrentNeighborhoodReader<'_> {
    fn exists(&mut self, id: &DocumentId) -> Result<bool, Error> {
        if let Some(value) = self.exists.get(id.as_str()) {
            return Ok(*value);
        }
        let value = self
            .documents
            .exists(self.workspace, id)
            .map_err(|_| Error::ProjectionUnavailable)?;
        self.exists.insert(id.as_str().to_string(), value);
        Ok(value)
    }

    fn current_record(&mut self, id: &DocumentId) -> Result<Option<GraphProjectionRecord>, Error> {
        if let Some(record) = self.records.get(id.as_str()) {
            return Ok(record.clone());
        }
        let record = if !self.exists(id)? {
            None
        } else {
            match self
                .projections
                .get_projection(self.workspace, id)
                .map_err(Error::from_projection_error)?
            {
                None => None,
                Some(record) => {
                    if record.graph().center_document_id() != id {
                        return Err(Error::CorruptedProjection);
                    }
                    let version = self
                        .versions
                        .load_current_version(self.workspace, id)
                        .map_err(|_| Error::ProjectionUnavailable)?;
                    if version
                        .as_ref()
                        .is_some_and(|v| v.as_str() == record.freshness_revision())
                    {
                        Some(record)
                    } else {
                        Some(
                            GraphProjectionRecord::new_with_revision(
                                KnowledgeGraph::new_with_center(
                                    id.clone(),
                                    vec![GraphNode::new_document(id.clone())],
                                    vec![],
                                    GraphProjectionStatus::Degraded,
                                )
                                .map_err(|_| Error::CorruptedProjection)?,
                                record.freshness_revision(),
                            )
                            .map_err(Error::from_projection_error)?,
                        )
                    }
                }
            }
        };
        self.records.insert(id.as_str().to_string(), record.clone());
        Ok(record)
    }

    fn neighborhood(
        &mut self,
        center: &DocumentId,
        direction: LocalGraphDirection,
    ) -> Result<Option<GraphProjectionRecord>, Error> {
        let Some(record) = self.current_record(center)? else {
            return Ok(None);
        };
        let mut nodes = Vec::new();
        for node in record.graph().nodes() {
            if let Some(id) = node.document_id()
                && !self.exists(id)?
            {
                continue;
            }
            nodes.push(node.clone());
        }
        let mut node_ids = nodes
            .iter()
            .map(|n| n.id().to_string())
            .collect::<HashSet<_>>();
        let mut edges = record
            .graph()
            .edges()
            .iter()
            .filter(|e| {
                (e.source_id() == center.as_str() || e.kind() == GraphEdgeKind::CanvasRelation)
                    && node_ids.contains(e.source_id())
                    && node_ids.contains(e.target_id())
            })
            .cloned()
            .collect::<Vec<_>>();
        let mut status = record.graph().status();
        if direction != LocalGraphDirection::Outgoing {
            if self.incoming_remaining == 0 {
                status = GraphProjectionStatus::Degraded;
            } else {
                let page = self
                    .backlinks
                    .list_backlinks_page(
                        self.workspace,
                        center,
                        BacklinkPageRequest::new(0, self.incoming_remaining)
                            .expect("bounded remaining page"),
                    )
                    .map_err(|_| Error::ProjectionUnavailable)?;
                if page.records().len() > self.incoming_remaining {
                    return Err(Error::CorruptedProjection);
                }
                self.incoming_remaining -= page.records().len();
                if page.next_offset().is_some() {
                    status = GraphProjectionStatus::Degraded;
                }
                let mut seen = HashSet::new();
                for backlink in page.records() {
                    if backlink.target_document_id() != center {
                        return Err(Error::CorruptedProjection);
                    }
                    let source = backlink.source_document_id();
                    if source == center || !seen.insert(source.as_str()) || !self.exists(source)? {
                        continue;
                    }
                    let Some(incoming) = self.current_record(source)? else {
                        status = GraphProjectionStatus::Degraded;
                        continue;
                    };
                    if incoming.graph().status() != GraphProjectionStatus::Clean {
                        status = GraphProjectionStatus::Degraded;
                    }
                    for edge in incoming.graph().edges().iter().filter(|e| {
                        e.kind() == GraphEdgeKind::DocumentLink
                            && e.source_id() == source.as_str()
                            && e.target_id() == center.as_str()
                    }) {
                        if node_ids.insert(source.as_str().to_string()) {
                            nodes.push(GraphNode::new_document(source.clone()));
                        }
                        edges.push(edge.clone());
                    }
                }
            }
        }
        let graph = KnowledgeGraph::new_with_center(center.clone(), nodes, edges, status)
            .map_err(|_| Error::CorruptedProjection)?;
        Ok(Some(
            GraphProjectionRecord::new_with_revision(graph, record.freshness_revision())
                .map_err(Error::from_projection_error)?,
        ))
    }
}
