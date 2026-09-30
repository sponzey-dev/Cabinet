use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::knowledge_asset_metadata::{
    KnowledgeAssetMediaType, KnowledgeAssetMetadata, KnowledgeAssetMetadataPort,
    KnowledgeAssetMetadataPortError,
};
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSourceRevision,
};
use cabinet_usecases::read_current_asset_metadata::{
    ReadCurrentAssetMetadataError, ReadCurrentAssetMetadataInput, ReadCurrentAssetMetadataUsecase,
};

#[test]
fn read_scoped_request_returns_only_safe_current_asset_metadata() {
    let resource = resource();
    let output = ReadCurrentAssetMetadataUsecase::new()
        .execute(
            ReadCurrentAssetMetadataInput::new(read_context(), resource.clone()),
            &FakePort::available(resource.clone()),
        )
        .expect("asset metadata");

    assert_eq!(output.asset().resource(), &resource);
    assert_eq!(output.asset().label().as_str(), "diagram.pdf");
    assert_eq!(output.asset().media_type().as_str(), "application/pdf");
    assert_eq!(output.asset().citation().as_str(), "citation:v1:asset_1");
    assert_eq!(
        output.asset().source_revision().as_str(),
        "source-revision:v1:current_1"
    );
}

#[test]
fn missing_read_scope_denies_before_asset_port_io() {
    let port = FakePort::available(resource());
    let error = ReadCurrentAssetMetadataUsecase::new()
        .execute(
            ReadCurrentAssetMetadataInput::new(search_context(), resource()),
            &port,
        )
        .expect_err("denied");

    assert_eq!(error, ReadCurrentAssetMetadataError::AccessDenied);
    assert_eq!(port.calls.get(), 0);
}

#[test]
fn typed_port_failures_remain_fail_closed() {
    for (port, expected) in [
        (
            FakePort::failing(KnowledgeAssetMetadataPortError::NotFound),
            ReadCurrentAssetMetadataError::NotFound,
        ),
        (
            FakePort::failing(KnowledgeAssetMetadataPortError::IndexStale),
            ReadCurrentAssetMetadataError::IndexStale,
        ),
        (
            FakePort::failing(KnowledgeAssetMetadataPortError::CorruptedProjection),
            ReadCurrentAssetMetadataError::CorruptedProjection,
        ),
    ] {
        let error = ReadCurrentAssetMetadataUsecase::new()
            .execute(
                ReadCurrentAssetMetadataInput::new(read_context(), resource()),
                &port,
            )
            .expect_err("safe failure");
        assert_eq!(error, expected);
    }
}

struct FakePort {
    result: Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError>,
    calls: std::cell::Cell<u8>,
}

impl FakePort {
    fn available(resource: KnowledgeResourceHandle) -> Self {
        Self {
            result: Ok(KnowledgeAssetMetadata::new(
                resource,
                KnowledgePresentationTitle::new("diagram.pdf").unwrap(),
                KnowledgeAssetMediaType::new("application/pdf").unwrap(),
                KnowledgeCitationAnchor::new("citation:v1:asset_1").unwrap(),
                KnowledgeSourceRevision::new("source-revision:v1:current_1").unwrap(),
            )),
            calls: std::cell::Cell::new(0),
        }
    }

    fn failing(error: KnowledgeAssetMetadataPortError) -> Self {
        Self {
            result: Err(error),
            calls: std::cell::Cell::new(0),
        }
    }
}

impl KnowledgeAssetMetadataPort for FakePort {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        self.calls.set(self.calls.get().saturating_add(1));
        self.result.clone()
    }
}

fn resource() -> KnowledgeResourceHandle {
    KnowledgeResourceHandle::new("resource:v1:asset_1").unwrap()
}

fn read_context() -> TrustedAccessContext {
    context(vec![ToolScope::Read])
}

fn search_context() -> TrustedAccessContext {
    context(vec![ToolScope::Search])
}

fn context(scopes: Vec<ToolScope>) -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("owner").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("test").unwrap(),
        scopes,
    )
    .unwrap()
}
