use cabinet_adapters::{
    durable_local_graph_projection::DurableLocalGraphProjectionStore,
    durable_local_link_index::DurableLocalLinkIndex,
    local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT,
    local_current_document_version_pointer::LocalCurrentDocumentVersionPointer,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_usecases::graph::{GetLinkOverviewError, GetLinkOverviewInput, GetLinkOverviewUsecase};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentBacklinksRequest {
    pub workspace_id: String,
    pub document_id: String,
    pub cursor: Option<String>,
    pub limit: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDocumentBacklinksResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<&'static str>,
    pub retryable: bool,
}

pub struct DesktopDocumentBacklinksRuntime {
    documents: LocalDocumentRepository,
    links: DurableLocalLinkIndex,
    projections: DurableLocalGraphProjectionStore,
    versions: LocalCurrentDocumentVersionPointer,
}
impl DesktopDocumentBacklinksRuntime {
    pub fn new(root: PathBuf) -> Self {
        Self {
            documents: LocalDocumentRepository::new(root.join("authoring-current")),
            links: DurableLocalLinkIndex::new(root.clone()),
            projections: DurableLocalGraphProjectionStore::new(root.clone()),
            versions: LocalCurrentDocumentVersionPointer::new(
                root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
        }
    }
    pub fn execute(
        &self,
        request: DesktopDocumentBacklinksRequest,
    ) -> DesktopDocumentBacklinksResponse {
        if request.limit > 50 {
            return failure(GetLinkOverviewError::InvalidInput);
        }
        match GetLinkOverviewUsecase::new().execute_current(
            GetLinkOverviewInput::new(
                &request.workspace_id,
                &request.document_id,
                request.cursor.as_deref(),
                request.limit,
            ),
            &self.links,
            &self.documents,
            &self.projections,
            &self.versions,
        ) {
            Ok(output) => {
                let mut data = serde_json::json!({
                    "queryName": "get-link-overview", "workspaceId": request.workspace_id, "documentId": request.document_id,
                    "backlinks": output.sources().iter().map(|source| serde_json::json!({
                        "workspaceId": request.workspace_id, "sourceDocumentId": source.id().as_str(),
                        "targetDocumentId": request.document_id, "sourceTitle": source.title().as_str(),
                        // This surface has no user-owned folder breadcrumb. Do not display its storage path.
                        "sourcePath": "",
                    })).collect::<Vec<_>>()
                });
                if let Some(cursor) = output.next_cursor() {
                    data["nextCursor"] = cursor.into();
                }
                DesktopDocumentBacklinksResponse {
                    ok: true,
                    data: Some(data),
                    error_code: None,
                    retryable: false,
                }
            }
            Err(error) => failure(error),
        }
    }
}

fn failure(error: GetLinkOverviewError) -> DesktopDocumentBacklinksResponse {
    let code = match error {
        GetLinkOverviewError::InvalidInput => "LINK_OVERVIEW_INVALID_INPUT",
        GetLinkOverviewError::DocumentNotFound => "LINK_OVERVIEW_DOCUMENT_NOT_FOUND",
        GetLinkOverviewError::ProjectionUnavailable => "LINK_OVERVIEW_PROJECTION_UNAVAILABLE",
    };
    DesktopDocumentBacklinksResponse {
        ok: false,
        data: None,
        error_code: Some(code),
        retryable: error == GetLinkOverviewError::ProjectionUnavailable,
    }
}
