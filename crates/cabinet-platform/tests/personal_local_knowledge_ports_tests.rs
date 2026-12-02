use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use cabinet_domain::{
    access_context::{AccessAudience, TrustedAccessContext},
    document::DocumentBodyPolicy,
    tool::ToolScope,
    user::UserId,
    workspace::WorkspaceId,
};
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use cabinet_ports::{
    knowledge_read::{KnowledgeReadPort, KnowledgeReadPortError},
    knowledge_recent_changes::{KnowledgeRecentChangesPort, KnowledgeRecentChangesRequest},
    knowledge_related::{KnowledgeRelatedPort, KnowledgeRelatedPortError, KnowledgeRelatedRequest},
    knowledge_search::{
        KnowledgeResourceHandle, KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind,
    },
};

#[test]
fn opens_one_personal_local_port_set_for_current_search_read_related_and_recent_queries() {
    let root = TestRoot::new();
    let ports =
        PersonalLocalKnowledgePorts::open(root.path(), DocumentBodyPolicy::new(64 * 1024).unwrap())
            .expect("personal-local ports");
    let context = context();
    let resource = KnowledgeResourceHandle::new("resource:v1:missing").unwrap();

    assert!(ports
        .search_current(
            &context,
            KnowledgeSearchQuery::new("cabinet", vec![KnowledgeSourceKind::Document], 20, None)
                .unwrap(),
        )
        .unwrap()
        .results()
        .is_empty());
    assert_eq!(
        ports.read_current(&context, &resource),
        Err(KnowledgeReadPortError::NotFound)
    );
    assert_eq!(
        ports.list_current_related(
            &context,
            KnowledgeRelatedRequest::new(resource, 20).unwrap(),
        ),
        Err(KnowledgeRelatedPortError::NotFound)
    );
    assert!(ports
        .list_recent_current_changes(
            &context,
            KnowledgeRecentChangesRequest::new(20, None).unwrap()
        )
        .unwrap()
        .items()
        .is_empty());
}

fn context() -> TrustedAccessContext {
    TrustedAccessContext::new(
        UserId::new("local-user").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AccessAudience::new("mcp").unwrap(),
        vec![ToolScope::Search, ToolScope::Read, ToolScope::Query],
    )
    .unwrap()
}

struct TestRoot(PathBuf);
impl TestRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("cabinet-mcp-ports-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}
impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
