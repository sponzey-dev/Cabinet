use cabinet_domain::access_context::{
    AccessAudience, TrustedAccessContext, TrustedAccessContextError,
};
use cabinet_domain::tool::ToolScope;
use cabinet_domain::user::UserId;
use cabinet_domain::workspace::WorkspaceId;

#[test]
fn trusted_access_context_keeps_validated_identity_scope_and_audience_separate() {
    let context = TrustedAccessContext::new(
        UserId::new("actor-1").expect("actor"),
        WorkspaceId::new("workspace-1").expect("workspace"),
        AccessAudience::new("cabinet-client").expect("audience"),
        vec![ToolScope::Read, ToolScope::Search],
    )
    .expect("trusted context");

    assert_eq!(context.actor().as_str(), "actor-1");
    assert_eq!(context.workspace().as_str(), "workspace-1");
    assert_eq!(context.audience().as_str(), "cabinet-client");
    assert!(context.allows(ToolScope::Read));
    assert!(context.allows(ToolScope::Search));
    assert!(!context.allows(ToolScope::Query));
}

#[test]
fn trusted_access_context_rejects_empty_or_control_audience_and_empty_scope() {
    assert_eq!(
        AccessAudience::new(" \n ").expect_err("invalid audience"),
        TrustedAccessContextError::InvalidAudience
    );
    assert_eq!(
        TrustedAccessContext::new(
            UserId::new("actor-1").expect("actor"),
            WorkspaceId::new("workspace-1").expect("workspace"),
            AccessAudience::new("cabinet-client").expect("audience"),
            vec![],
        )
        .expect_err("missing scope"),
        TrustedAccessContextError::MissingScope
    );
}
