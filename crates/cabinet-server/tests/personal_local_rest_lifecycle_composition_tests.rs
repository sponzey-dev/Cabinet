use std::{
    cell::Cell,
    io::{Read, Write},
    net::TcpStream,
    rc::Rc,
    thread,
    time::Duration,
};

use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_ports::local_bearer_credential::{
    LocalBearerCredentialPortError, LocalBearerCredentialStore, LocalBearerGenerator,
    LocalBearerSecret, PresentedLocalBearer,
};
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessRecord,
    },
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
    knowledge_asset_metadata::{
        KnowledgeAssetMetadata, KnowledgeAssetMetadataPort, KnowledgeAssetMetadataPortError,
    },
    knowledge_read::{KnowledgeCurrentDocument, KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_recent_changes::{
        KnowledgeRecentChangesPage, KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError,
    },
    knowledge_related::{KnowledgeRelatedPage, KnowledgeRelatedPort, KnowledgeRelatedPortError},
    knowledge_search::{
        KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError, KnowledgeSearchQuery,
    },
};
use cabinet_server::personal_local_rest_executor::PersonalLocalRestKnowledgePorts;
use cabinet_server::personal_local_rest_lifecycle_composition::PersonalLocalRestLifecycleEffects;
use cabinet_usecases::{
    local_listener_lifecycle::LocalListenerLifecycleEffect,
    local_listener_lifecycle_executor::execute_effect,
};

#[test]
fn bind_effect_publishes_only_a_live_actual_endpoint_and_stop_effect_closes_it() {
    let effects = PersonalLocalRestLifecycleEffects::new(Generator, Store(None));
    let bound = execute_effect(LocalListenerLifecycleEffect::BindLoopback, &effects);
    let endpoint = match bound {
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::BindSucceeded(
            endpoint,
        ) => endpoint,
        other => panic!("unexpected bind event: {other:?}"),
    };
    let address = endpoint.as_str().strip_prefix("http://").expect("scheme");
    TcpStream::connect(address).expect("live loopback endpoint");

    assert!(matches!(
        execute_effect(LocalListenerLifecycleEffect::StopListener, &effects),
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::ShutdownSucceeded
    ));
    assert!(TcpStream::connect(address).is_err());
}

#[test]
fn prepare_and_stop_effects_rotate_then_revoke_the_injected_local_credential() {
    let calls = Rc::new(CredentialCalls::default());
    let effects =
        PersonalLocalRestLifecycleEffects::new(Generator, Store::tracked(Rc::clone(&calls)));
    assert!(matches!(
        execute_effect(LocalListenerLifecycleEffect::PrepareCredential, &effects),
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::CredentialPrepared
    ));
    assert!(matches!(
        execute_effect(LocalListenerLifecycleEffect::BindLoopback, &effects),
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::BindSucceeded(_)
    ));
    assert!(matches!(
        execute_effect(LocalListenerLifecycleEffect::StopListener, &effects),
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::ShutdownSucceeded
    ));
    assert_eq!(calls.replaced.get(), 1);
    assert_eq!(calls.revoked.get(), 1);
}

#[test]
fn lifecycle_effect_reveals_a_rotated_bearer_once_only_to_the_explicit_boundary() {
    let effects = PersonalLocalRestLifecycleEffects::new(Generator, Store(None));
    assert!(matches!(
        execute_effect(LocalListenerLifecycleEffect::PrepareCredential, &effects),
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::CredentialPrepared
    ));

    assert_eq!(
        effects
            .take_generated_credential()
            .expect("one-time reveal")
            .expose_for_explicit_copy(),
        "a".repeat(32)
    );
    assert!(effects.take_generated_credential().is_none());
}

#[test]
fn enabled_composition_owner_serves_an_actual_request_before_stop_releases_the_socket() {
    let effects = PersonalLocalRestLifecycleEffects::new(Generator, Store(None));
    execute_effect(LocalListenerLifecycleEffect::PrepareCredential, &effects);
    let endpoint = match execute_effect(LocalListenerLifecycleEffect::BindLoopback, &effects) {
        cabinet_usecases::local_listener_lifecycle::LocalListenerLifecycleEvent::BindSucceeded(
            endpoint,
        ) => endpoint,
        other => panic!("unexpected bind event: {other:?}"),
    };
    let address = endpoint
        .as_str()
        .strip_prefix("http://")
        .expect("scheme")
        .to_string();
    let client = thread::spawn(move || {
        let mut stream = TcpStream::connect(address).expect("connect");
        stream.write_all(format!("POST /api/v2/unknown HTTP/1.1\r\nHost: ignored\r\nAuthorization: Bearer {}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}", "a".repeat(32)).as_bytes()).expect("request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("response");
        response
    });
    let rate = Rate;
    let mut audit = Audit;
    let ports = NoCallPorts;
    let served = (0..100).any(|_| {
        match effects.try_serve_one(
            context(),
            &rate,
            &mut audit,
            PersonalLocalRestKnowledgePorts::new(&ports, &ports, &ports, &ports),
        ) {
            Ok(true) => true,
            Ok(false) => {
                thread::sleep(Duration::from_millis(1));
                false
            }
            Err(_) => panic!("serve"),
        }
    });
    assert!(
        served,
        "client was not accepted before bounded retry elapsed"
    );
    assert!(client.join().expect("client").starts_with("HTTP/1.1 404"));
    execute_effect(LocalListenerLifecycleEffect::StopListener, &effects);
    assert!(
        TcpStream::connect(endpoint.as_str().strip_prefix("http://").expect("scheme")).is_err()
    );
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

struct Generator;
impl LocalBearerGenerator for Generator {
    fn generate(&mut self) -> Result<LocalBearerSecret, LocalBearerCredentialPortError> {
        LocalBearerSecret::new(&"a".repeat(32))
            .map_err(|_| LocalBearerCredentialPortError::Unavailable)
    }
}
struct Store(Option<Rc<CredentialCalls>>);
impl Store {
    fn tracked(calls: Rc<CredentialCalls>) -> Self {
        Self(Some(calls))
    }
}
impl LocalBearerCredentialStore for Store {
    fn replace(&mut self, _: LocalBearerSecret) -> Result<(), LocalBearerCredentialPortError> {
        if let Some(calls) = &self.0 {
            calls.replaced.set(calls.replaced.get() + 1);
        }
        Ok(())
    }
    fn matches(&self, _: &PresentedLocalBearer) -> Result<bool, LocalBearerCredentialPortError> {
        Ok(true)
    }
    fn revoke(&mut self) -> Result<(), LocalBearerCredentialPortError> {
        if let Some(calls) = &self.0 {
            calls.revoked.set(calls.revoked.get() + 1);
        }
        Ok(())
    }
}
#[derive(Default)]
struct CredentialCalls {
    replaced: Cell<u8>,
    revoked: Cell<u8>,
}

struct Rate;
impl KnowledgeAccessRateLimitPort for Rate {
    fn check_knowledge_access_rate_limit(
        &self,
        _: &KnowledgeAccessRateLimitKey,
        _: cabinet_ports::knowledge_access_audit::KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        Ok(KnowledgeAccessRateLimitDecision::Allowed)
    }
}
struct Audit;
impl KnowledgeAccessAuditPort for Audit {
    fn append_knowledge_access(
        &mut self,
        _: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        Ok(())
    }
}
struct NoCallPorts;
impl KnowledgeSearchPort for NoCallPorts {
    fn search_current(
        &self,
        _: &TrustedAccessContext,
        _: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        Err(KnowledgeSearchPortError::StorageUnavailable)
    }
}
impl KnowledgeReadPort for NoCallPorts {
    fn read_current(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError> {
        Err(KnowledgeReadPortError::StorageUnavailable)
    }
}
impl KnowledgeRelatedPort for NoCallPorts {
    fn list_current_related(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_related::KnowledgeRelatedRequest,
    ) -> Result<KnowledgeRelatedPage, KnowledgeRelatedPortError> {
        Err(KnowledgeRelatedPortError::StorageUnavailable)
    }
}
impl KnowledgeRecentChangesPort for NoCallPorts {
    fn list_recent_current_changes(
        &self,
        _: &TrustedAccessContext,
        _: cabinet_ports::knowledge_recent_changes::KnowledgeRecentChangesRequest,
    ) -> Result<KnowledgeRecentChangesPage, KnowledgeRecentChangesPortError> {
        Err(KnowledgeRecentChangesPortError::StorageUnavailable)
    }
}
impl KnowledgeAssetMetadataPort for NoCallPorts {
    fn read_current_asset_metadata(
        &self,
        _: &TrustedAccessContext,
        _: &cabinet_ports::knowledge_search::KnowledgeResourceHandle,
    ) -> Result<KnowledgeAssetMetadata, KnowledgeAssetMetadataPortError> {
        Err(KnowledgeAssetMetadataPortError::StorageUnavailable)
    }
}
