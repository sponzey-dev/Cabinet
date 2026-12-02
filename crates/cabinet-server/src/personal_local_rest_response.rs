use crate::{
    personal_local_rest_access_guard::PersonalLocalRestAccessGuardError,
    personal_local_rest_arguments::PersonalLocalRestArgumentsError,
    personal_local_rest_executor::{
        PersonalLocalRestKnowledgeExecution, PersonalLocalRestKnowledgeExecutorError,
    },
};
use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_ports::{
    knowledge_recent_changes::{KnowledgeChangeKind, KnowledgeRecentChangeSourceKind},
    knowledge_related::KnowledgeRelationKind,
    knowledge_search::KnowledgeSourceKind,
};
use serde_json::{json, Value};

/// Closed HTTP status vocabulary for the personal-local REST adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestStatus {
    BadRequest,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    TooManyRequests,
    InternalServerError,
}
/// Content-free REST error body and status, before HTTP response writing.
pub struct PersonalLocalRestErrorResponse {
    status: PersonalLocalRestStatus,
    code: &'static str,
}
impl PersonalLocalRestErrorResponse {
    pub const fn status(&self) -> PersonalLocalRestStatus {
        self.status
    }
    pub const fn code(&self) -> &'static str {
        self.code
    }
    pub fn body(&self) -> Value {
        json!({"error":{"code":self.code}})
    }
}
/// Pure safe REST response/error mapper.
#[derive(Debug, Clone, Copy, Default)]
pub struct PersonalLocalRestResponseMapper;
impl PersonalLocalRestResponseMapper {
    pub const fn new() -> Self {
        Self
    }
    /// Renders only public-safe current knowledge values and opaque v2 resource URIs.
    pub fn success(&self, output: PersonalLocalRestKnowledgeExecution) -> Value {
        match output {
            PersonalLocalRestKnowledgeExecution::Search(page) => {
                json!({"items": page.results().iter().map(|item| json!({"resource": uri(search_kind(item.source_kind()), item.resource()), "title": item.title().as_str(), "snippet": item.snippet().as_str(), "citation": item.citation().as_str(), "source": source(item.source_kind()), "source_revision": item.source_revision().as_str()})).collect::<Vec<_>>(), "source_revision": page.source_revision().as_str(), "next_cursor": page.next_cursor().map(|cursor| cursor.as_str())})
            }
            PersonalLocalRestKnowledgeExecution::ReadDocument(document) => {
                json!({"resource": uri(V2PublicResourceKind::Document, document.resource()), "title": document.title().as_str(), "markdown": document.markdown().as_str(), "source_revision": document.source_revision().as_str()})
            }
            PersonalLocalRestKnowledgeExecution::ReadAssetMetadata(asset) => {
                json!({"resource": uri(V2PublicResourceKind::Asset, asset.resource()), "label": asset.label().as_str(), "media_type": asset.media_type().as_str(), "citation": asset.citation().as_str(), "source_revision": asset.source_revision().as_str()})
            }
            PersonalLocalRestKnowledgeExecution::ListRelated(page) => {
                json!({"items": page.items().iter().map(|item| json!({"resource": uri(V2PublicResourceKind::Document, item.resource()), "title": item.title().as_str(), "relation_kind": relation(item.kind())})).collect::<Vec<_>>(), "source_revision": page.source_revision().as_str()})
            }
            PersonalLocalRestKnowledgeExecution::ListRecent(page) => {
                json!({"items": page.items().iter().map(|item| json!({"resource": uri(recent_kind(item.source_kind()), item.resource()), "summary": item.summary().as_str(), "change_kind": change(item.kind()), "changed_at": item.changed_at().as_str(), "source_revision": item.source_revision().as_str()})).collect::<Vec<_>>(), "source_revision": page.source_revision().as_str(), "next_cursor": page.next_cursor().map(|cursor| cursor.as_str())})
            }
        }
    }
    pub const fn argument_error(
        &self,
        _: PersonalLocalRestArgumentsError,
    ) -> PersonalLocalRestErrorResponse {
        error(
            PersonalLocalRestStatus::BadRequest,
            "personal_local_rest.invalid_request",
        )
    }
    pub const fn access_error(
        &self,
        reason: PersonalLocalRestAccessGuardError,
    ) -> PersonalLocalRestErrorResponse {
        match reason {
            PersonalLocalRestAccessGuardError::Unauthorized => error_response(
                PersonalLocalRestStatus::Unauthorized,
                "personal_local_rest.unauthorized",
            ),
            PersonalLocalRestAccessGuardError::RateLimited { .. } => error_response(
                PersonalLocalRestStatus::TooManyRequests,
                "personal_local_rest.rate_limited",
            ),
            PersonalLocalRestAccessGuardError::Unavailable => error_response(
                PersonalLocalRestStatus::InternalServerError,
                "personal_local_rest.unavailable",
            ),
            PersonalLocalRestAccessGuardError::Execution(reason) => self.execution_error(reason),
        }
    }
    pub const fn execution_error(
        &self,
        reason: PersonalLocalRestKnowledgeExecutorError,
    ) -> PersonalLocalRestErrorResponse {
        match reason {
            PersonalLocalRestKnowledgeExecutorError::AccessDenied => error_response(
                PersonalLocalRestStatus::Forbidden,
                "personal_local_rest.forbidden",
            ),
            PersonalLocalRestKnowledgeExecutorError::NotFound => error_response(
                PersonalLocalRestStatus::NotFound,
                "personal_local_rest.not_found",
            ),
            PersonalLocalRestKnowledgeExecutorError::IndexStale => error_response(
                PersonalLocalRestStatus::Conflict,
                "personal_local_rest.index_stale",
            ),
            PersonalLocalRestKnowledgeExecutorError::StorageUnavailable
            | PersonalLocalRestKnowledgeExecutorError::CorruptedProjection => error_response(
                PersonalLocalRestStatus::InternalServerError,
                "personal_local_rest.unavailable",
            ),
        }
    }
}
fn uri(
    kind: V2PublicResourceKind,
    handle: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
) -> String {
    V2PublicResourceUri::from_handle(kind, handle)
        .as_str()
        .to_string()
}
fn search_kind(kind: KnowledgeSourceKind) -> V2PublicResourceKind {
    match kind {
        KnowledgeSourceKind::Document => V2PublicResourceKind::Document,
        KnowledgeSourceKind::AssetMetadata => V2PublicResourceKind::Asset,
    }
}
fn source(kind: KnowledgeSourceKind) -> &'static str {
    match kind {
        KnowledgeSourceKind::Document => "document",
        KnowledgeSourceKind::AssetMetadata => "asset_metadata",
    }
}
fn recent_kind(kind: KnowledgeRecentChangeSourceKind) -> V2PublicResourceKind {
    match kind {
        KnowledgeRecentChangeSourceKind::Document => V2PublicResourceKind::Document,
        KnowledgeRecentChangeSourceKind::AssetMetadata => V2PublicResourceKind::Asset,
    }
}
fn relation(kind: KnowledgeRelationKind) -> &'static str {
    match kind {
        KnowledgeRelationKind::OutgoingLink => "outgoing_link",
        KnowledgeRelationKind::IncomingLink => "incoming_link",
    }
}
fn change(kind: KnowledgeChangeKind) -> &'static str {
    match kind {
        KnowledgeChangeKind::Created => "created",
        KnowledgeChangeKind::Updated => "updated",
        KnowledgeChangeKind::Restored => "restored",
        KnowledgeChangeKind::Renamed => "renamed",
        KnowledgeChangeKind::AssetAttached => "asset_attached",
        KnowledgeChangeKind::AssetDetached => "asset_detached",
    }
}
const fn error(
    status: PersonalLocalRestStatus,
    code: &'static str,
) -> PersonalLocalRestErrorResponse {
    PersonalLocalRestErrorResponse { status, code }
}
const fn error_response(
    status: PersonalLocalRestStatus,
    code: &'static str,
) -> PersonalLocalRestErrorResponse {
    error(status, code)
}
