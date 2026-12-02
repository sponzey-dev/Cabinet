use serde_json::{json, Map, Value};

use crate::adapter::{HttpMethod, RouteRegistry};

/// Closed operation selector shared by the REST route allowlist and its input mapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonalLocalRestOperation {
    Search,
    ReadDocument,
    ReadAssetMetadata,
    ListRelated,
    ListRecent,
}

impl PersonalLocalRestOperation {
    const ALL: [Self; 5] = [
        Self::Search,
        Self::ReadDocument,
        Self::ReadAssetMetadata,
        Self::ListRelated,
        Self::ListRecent,
    ];

    pub const fn method(self) -> HttpMethod {
        match self {
            Self::ListRecent => HttpMethod::Get,
            Self::Search | Self::ReadDocument | Self::ReadAssetMetadata | Self::ListRelated => {
                HttpMethod::Post
            }
        }
    }

    pub const fn path(self) -> &'static str {
        match self {
            Self::Search => "/api/v2/knowledge/search",
            Self::ReadDocument => "/api/v2/knowledge/documents/read",
            Self::ReadAssetMetadata => "/api/v2/knowledge/assets/metadata/read",
            Self::ListRelated => "/api/v2/knowledge/related",
            Self::ListRecent => "/api/v2/knowledge/recent",
        }
    }

    pub const fn operation_id(self) -> &'static str {
        match self {
            Self::Search => "personal_local_knowledge.search",
            Self::ReadDocument => "personal_local_knowledge.read_document",
            Self::ReadAssetMetadata => "personal_local_knowledge.read_asset_metadata",
            Self::ListRelated => "personal_local_knowledge.list_related",
            Self::ListRecent => "personal_local_knowledge.list_recent",
        }
    }

    fn openapi_method(self) -> &'static str {
        match self.method() {
            HttpMethod::Get => "get",
            HttpMethod::Post => "post",
            HttpMethod::Delete | HttpMethod::Put => unreachable!("personal-local API is read-only"),
        }
    }
}

/// Looks up a personal-local operation without falling back to legacy routes.
pub fn personal_local_rest_operation(
    method: HttpMethod,
    path: &str,
) -> Option<PersonalLocalRestOperation> {
    PersonalLocalRestOperation::ALL
        .into_iter()
        .find(|operation| operation.method() == method && operation.path() == path)
}

/// Returns the only routes a personal-local REST listener may register.
pub fn personal_local_rest_routes() -> RouteRegistry {
    PersonalLocalRestOperation::ALL
        .into_iter()
        .fold(RouteRegistry::new(), |registry, operation| {
            registry.with_route(
                operation.method(),
                operation.path(),
                operation.operation_id(),
            )
        })
}

/// Returns the OpenAPI contract derived from the personal-local route allowlist.
pub fn personal_local_rest_openapi() -> Value {
    let mut paths = Map::new();
    for operation in PersonalLocalRestOperation::ALL {
        paths.insert(
            operation.path().to_string(),
            json!({
                operation.openapi_method(): {
                    "operationId": operation.operation_id(),
                    "security": [{ "localBearer": [] }],
                    "responses": {
                        "200": { "description": "Safe current knowledge result" },
                        "401": { "description": "Missing or invalid local bearer" },
                        "403": { "description": "Scope denied" },
                        "404": { "description": "Current resource not found" },
                        "409": { "description": "Current projection is stale" },
                        "429": { "description": "Local request limit exceeded" },
                        "500": { "description": "Local dependency unavailable" }
                    }
                }
            }),
        );
    }

    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Sponzey Cabinet Personal-Local Knowledge API",
            "version": "2.0.0"
        },
        "paths": paths,
        "components": {
            "securitySchemes": {
                "localBearer": {
                    "type": "http",
                    "scheme": "bearer"
                }
            }
        }
    })
}
