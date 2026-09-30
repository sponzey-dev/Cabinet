use cabinet_core::v2_public_resource_uri::{V2PublicResourceKind, V2PublicResourceUri};
use cabinet_ports::{
    knowledge_recent_changes::{KnowledgeRecentChangesCursor, KnowledgeRecentChangesRequest},
    knowledge_related::KnowledgeRelatedRequest,
    knowledge_search::{
        KnowledgeResourceHandle, KnowledgeSearchCursor, KnowledgeSearchQuery, KnowledgeSourceKind,
    },
};
use serde_json::Value;

use crate::personal_local_rest_contract::PersonalLocalRestOperation;

const DEFAULT_LIMIT: usize = 20;

/// Typed current-knowledge input decoded from one closed personal-local REST operation.
pub enum PersonalLocalRestArguments {
    Search(KnowledgeSearchQuery),
    ReadDocument(KnowledgeResourceHandle),
    ReadAssetMetadata(KnowledgeResourceHandle),
    ListRelated(KnowledgeRelatedRequest),
    ListRecent(KnowledgeRecentChangesRequest),
}

impl PersonalLocalRestArguments {
    /// Rejects unknown fields and produces port values without carrying JSON or authority fields.
    pub fn from_json(
        operation: PersonalLocalRestOperation,
        value: &Value,
    ) -> Result<Self, PersonalLocalRestArgumentsError> {
        match operation {
            PersonalLocalRestOperation::Search => search(value),
            PersonalLocalRestOperation::ReadDocument => {
                only(value, &["uri"])?;
                resource_uri(value, V2PublicResourceKind::Document).map(Self::ReadDocument)
            }
            PersonalLocalRestOperation::ReadAssetMetadata => {
                only(value, &["uri"])?;
                resource_uri(value, V2PublicResourceKind::Asset).map(Self::ReadAssetMetadata)
            }
            PersonalLocalRestOperation::ListRelated => related(value),
            PersonalLocalRestOperation::ListRecent => recent(value),
        }
    }

    pub fn resource(&self) -> Option<&KnowledgeResourceHandle> {
        match self {
            Self::ReadDocument(resource) | Self::ReadAssetMetadata(resource) => Some(resource),
            Self::ListRelated(request) => Some(request.resource()),
            Self::Search(_) | Self::ListRecent(_) => None,
        }
    }
}

/// Content-free REST boundary failure for every malformed or unauthorized input shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestArgumentsError {
    InvalidRequest,
}

fn search(value: &Value) -> Result<PersonalLocalRestArguments, PersonalLocalRestArgumentsError> {
    only(value, &["text", "sources", "limit", "cursor"])?;
    let sources = value
        .get("sources")
        .and_then(Value::as_array)
        .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)
                .and_then(|source| {
                    KnowledgeSourceKind::from_key(source)
                        .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let cursor = optional_string(value, "cursor")?
        .map(KnowledgeSearchCursor::new)
        .transpose()
        .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)?;
    KnowledgeSearchQuery::new(string(value, "text")?, sources, limit(value)?, cursor)
        .map(PersonalLocalRestArguments::Search)
        .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)
}

fn resource_uri(
    value: &Value,
    kind: V2PublicResourceKind,
) -> Result<KnowledgeResourceHandle, PersonalLocalRestArgumentsError> {
    V2PublicResourceUri::parse(string(value, "uri")?)
        .and_then(|uri| uri.decode_for(kind))
        .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)
}

fn related(value: &Value) -> Result<PersonalLocalRestArguments, PersonalLocalRestArgumentsError> {
    only(value, &["uri", "limit"])?;
    KnowledgeRelatedRequest::new(
        resource_uri(value, V2PublicResourceKind::Document)?,
        required_limit(value)?,
    )
    .map(PersonalLocalRestArguments::ListRelated)
    .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)
}

fn recent(value: &Value) -> Result<PersonalLocalRestArguments, PersonalLocalRestArgumentsError> {
    only(value, &["limit", "cursor"])?;
    let cursor = optional_string(value, "cursor")?
        .map(KnowledgeRecentChangesCursor::new)
        .transpose()
        .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)?;
    KnowledgeRecentChangesRequest::new(limit(value)?, cursor)
        .map(PersonalLocalRestArguments::ListRecent)
        .map_err(|_| PersonalLocalRestArgumentsError::InvalidRequest)
}

fn only(value: &Value, keys: &[&str]) -> Result<(), PersonalLocalRestArgumentsError> {
    value
        .as_object()
        .filter(|object| object.keys().all(|key| keys.contains(&key.as_str())))
        .map(|_| ())
        .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)
}
fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str, PersonalLocalRestArgumentsError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)
}
fn optional_string<'a>(
    value: &'a Value,
    key: &str,
) -> Result<Option<&'a str>, PersonalLocalRestArgumentsError> {
    value
        .get(key)
        .map(|entry| {
            entry
                .as_str()
                .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)
        })
        .transpose()
}
fn limit(value: &Value) -> Result<usize, PersonalLocalRestArgumentsError> {
    value
        .get("limit")
        .map(|entry| {
            entry
                .as_u64()
                .and_then(|number| usize::try_from(number).ok())
                .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)
        })
        .transpose()
        .map(|value| value.unwrap_or(DEFAULT_LIMIT))
}
fn required_limit(value: &Value) -> Result<usize, PersonalLocalRestArgumentsError> {
    value
        .get("limit")
        .ok_or(PersonalLocalRestArgumentsError::InvalidRequest)?;
    limit(value)
}
