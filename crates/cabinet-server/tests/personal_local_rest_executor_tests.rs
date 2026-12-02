use cabinet_domain::document::DocumentBodyPolicy;
use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_platform::{
    fts5_search_index::Fts5SearchIndex, personal_local_knowledge_ports::PersonalLocalKnowledgePorts,
};
use cabinet_ports::{
    knowledge_asset_metadata::{KnowledgeAssetMetadataPort, KnowledgeAssetMetadataPortError},
    knowledge_read::{KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_recent_changes::{KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError},
    knowledge_related::{KnowledgeRelatedPort, KnowledgeRelatedPortError},
    knowledge_search::{
        KnowledgeResourceHandle, KnowledgeSearchPort, KnowledgeSearchPortError,
        KnowledgeSearchQuery, KnowledgeSourceKind,
    },
};
use cabinet_server::{
    personal_local_rest_arguments::PersonalLocalRestArguments,
    personal_local_rest_executor::{
        PersonalLocalRestKnowledgeExecutor, PersonalLocalRestKnowledgeExecutorError,
        PersonalLocalRestKnowledgePorts,
    },
};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn desktop_owned_current_knowledge_bundle_supplies_every_rest_port_without_a_storage_path() {
    let root = std::env::temp_dir().join(format!(
        "cabinet-rest-ports-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
    let bundle = PersonalLocalKnowledgePorts::open(&root, DocumentBodyPolicy::new(4096).unwrap())
        .expect("desktop current-knowledge bundle");

    let result = PersonalLocalRestKnowledgeExecutor::new().execute(
        context(),
        PersonalLocalRestArguments::Search(
            KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 1, None)
                .unwrap(),
        ),
        &PersonalLocalRestKnowledgePorts::from_desktop_current_knowledge(&bundle),
    );

    assert!(result.is_ok());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn maps_common_usecase_failure_without_mcp_or_transport_details() {
    let ports = DenyingPorts;
    let arguments = PersonalLocalRestArguments::Search(
        KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 1, None).unwrap(),
    );
    assert!(matches!(
        PersonalLocalRestKnowledgeExecutor::new().execute(
            context(),
            arguments,
            &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports)
        ),
        Err(PersonalLocalRestKnowledgeExecutorError::AccessDenied)
    ));
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("cabinet-server").unwrap(),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .unwrap()
}
struct DenyingPorts;
impl KnowledgeSearchPort for DenyingPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<cabinet_ports::knowledge_search::KnowledgeSearchPage, KnowledgeSearchPortError>
    {
        Err(KnowledgeSearchPortError::AccessDenied)
    }
}
impl KnowledgeReadPort for DenyingPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<cabinet_ports::knowledge_read::KnowledgeCurrentDocument, KnowledgeReadPortError>
    {
        Err(KnowledgeReadPortError::StorageUnavailable)
    }
}
impl KnowledgeRelatedPort for DenyingPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<cabinet_ports::knowledge_related::KnowledgeRelatedPage, KnowledgeRelatedPortError>
    {
        Err(KnowledgeRelatedPortError::StorageUnavailable)
    }
}
impl KnowledgeRecentChangesPort for DenyingPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<
        cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesPage,
        KnowledgeRecentChangesPortError,
    > {
        Err(KnowledgeRecentChangesPortError::StorageUnavailable)
    }
}
impl KnowledgeAssetMetadataPort for DenyingPorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<
        cabinet_ports::knowledge_asset_metadata::KnowledgeAssetMetadata,
        KnowledgeAssetMetadataPortError,
    > {
        Err(KnowledgeAssetMetadataPortError::NotFound)
    }
}

#[test]
fn maps_current_read_asset_related_and_recent_failures_through_rest_boundary() {
    let ports = DenyingPorts;
    let resource = KnowledgeResourceHandle::new("resource:v1:document_42").unwrap();
    let asset = KnowledgeResourceHandle::new("resource:v1:asset_42").unwrap();
    let execute = |arguments| {
        PersonalLocalRestKnowledgeExecutor::new().execute(
            context(),
            arguments,
            &PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports)
                .with_asset_metadata(&ports),
        )
    };
    assert!(matches!(
        execute(PersonalLocalRestArguments::ReadDocument(resource.clone())),
        Err(PersonalLocalRestKnowledgeExecutorError::StorageUnavailable)
    ));
    assert!(matches!(
        execute(PersonalLocalRestArguments::ReadAssetMetadata(asset)),
        Err(PersonalLocalRestKnowledgeExecutorError::NotFound)
    ));
    assert!(matches!(
        execute(PersonalLocalRestArguments::ListRelated(
            cabinet_ports::knowledge_related::KnowledgeRelatedRequest::new(resource, 1).unwrap()
        )),
        Err(PersonalLocalRestKnowledgeExecutorError::StorageUnavailable)
    ));
    assert!(matches!(
        execute(PersonalLocalRestArguments::ListRecent(
            cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest::new(1, None)
                .unwrap()
        )),
        Err(PersonalLocalRestKnowledgeExecutorError::StorageUnavailable)
    ));
}
