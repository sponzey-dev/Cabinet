use cabinet_adapters::{
    local_capture_note_store::LocalCaptureNoteStore,
    local_create_document_revision_runtime::LOCAL_DOCUMENT_POINTER_ROOT,
    local_current_document_revision_projection::LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT,
    local_current_document_version_pointer::LocalCurrentDocumentVersionPointer,
    local_document_repository::LocalDocumentRepository,
};
use cabinet_desktop_shell::{
    DesktopInboxCompletionRequestDto, DesktopInboxQueryRequestDto, DesktopInboxRuntime,
    DesktopQuickCaptureRequestDto, DesktopQuickCaptureRuntime, DesktopQuickCaptureSourceDto,
};
use cabinet_domain::{capture_note::CaptureInboxStatus, workspace::WorkspaceId};
use cabinet_ports::{
    capture_inbox_query::CaptureInboxMetadataPageReader,
    current_document_version::CurrentDocumentVersionPointerPort,
    document_repository::DocumentRepository,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

struct Profile(PathBuf);
impl Profile {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("cabinet-inbox-open-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn capture(&self, body: &str) {
        assert!(
            DesktopQuickCaptureRuntime::new(self.0.clone(), 65_536)
                .unwrap()
                .execute(DesktopQuickCaptureRequestDto::new(
                    body,
                    DesktopQuickCaptureSourceDto::GlobalShortcut
                ))
                .ok
        );
    }
    fn metadata(&self) -> Vec<cabinet_domain::capture_note::CaptureInboxMetadata> {
        LocalCaptureNoteStore::new(self.0.clone())
            .list_inbox_metadata(&workspace(), None, None, 20)
            .unwrap()
            .records()
            .to_vec()
    }
}
impl Drop for Profile {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn workspace() -> WorkspaceId {
    WorkspaceId::new("workspace-1").unwrap()
}
fn page(inbox: &DesktopInboxRuntime) -> cabinet_desktop_shell::DesktopInboxQueryResponse {
    inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20))
}
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, at: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        if !at.exists() {
            return;
        }
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, result);
            } else {
                result.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut result = BTreeMap::new();
    for name in [
        LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT,
        "document-versions",
        LOCAL_DOCUMENT_POINTER_ROOT,
        "capture-note",
    ] {
        visit(root, &root.join(name), &mut result);
    }
    assert!(!result.is_empty());
    result
}

#[test]
fn inbox_current_title_and_exact_open_are_read_only_and_tokens_survive_refresh() {
    let profile = Profile::new();
    profile.capture("# 입력 검증\n본문은 목록에 노출하지 않음");
    let metadata = profile.metadata();
    let before = snapshot(&profile.0);
    let inbox = DesktopInboxRuntime::new(profile.0.clone());
    let first = page(&inbox);
    assert!(first.ok);
    assert_eq!(first.items[0].title, "입력 검증");
    let token = &first.items[0].completion_token;
    assert_eq!(
        &page(&inbox).items[0].completion_token,
        token,
        "refresh must retain row identity"
    );
    let wire = serde_json::to_string(&first).unwrap();
    for forbidden in [
        "documentId",
        "body",
        "path",
        "본문은 목록에 노출하지 않음",
        metadata[0].facts().document_id().as_str(),
    ] {
        assert!(!wire.contains(forbidden));
    }
    let opened = inbox.open(DesktopInboxCompletionRequestDto::new(token));
    assert!(opened.ok, "{opened:?}");
    assert_eq!(
        opened.document_id.as_deref(),
        Some(metadata[0].facts().document_id().as_str())
    );
    assert_eq!(profile.metadata()[0].status(), CaptureInboxStatus::Pending);
    assert_eq!(profile.metadata(), metadata);
    assert_eq!(snapshot(&profile.0), before);
}

#[test]
fn duplicate_titles_open_distinct_documents_without_title_matching() {
    let profile = Profile::new();
    profile.capture("# 같은 제목\n첫 번째");
    profile.capture("# 같은 제목\n두 번째");
    let inbox = DesktopInboxRuntime::new(profile.0.clone());
    let result = page(&inbox);
    assert_eq!(result.items.len(), 2);
    assert!(result.items.iter().all(|item| item.title == "같은 제목"));
    let mut opened = result
        .items
        .iter()
        .map(|item| {
            inbox
                .open(DesktopInboxCompletionRequestDto::new(
                    &item.completion_token,
                ))
                .document_id
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut expected = profile
        .metadata()
        .iter()
        .map(|item| item.facts().document_id().as_str().to_string())
        .collect::<Vec<_>>();
    opened.sort();
    expected.sort();
    assert_eq!(opened, expected);
}

#[test]
fn deleted_current_with_remaining_pointer_and_metadata_is_neither_listed_opened_nor_completed() {
    let profile = Profile::new();
    profile.capture("# 삭제 검증\n보존되는 이력");
    let inbox = DesktopInboxRuntime::new(profile.0.clone());
    let token = page(&inbox).items[0].completion_token.clone();
    let before_metadata = profile.metadata();
    let doc = before_metadata[0].facts().document_id();
    LocalDocumentRepository::new(profile.0.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT))
        .delete_current(&workspace(), doc)
        .unwrap();
    assert!(
        LocalCurrentDocumentVersionPointer::new(profile.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace(), doc)
            .unwrap()
            .is_some()
    );
    let before = snapshot(&profile.0);
    assert!(
        page(&inbox).items.is_empty(),
        "history/pointer cannot revive deleted current"
    );
    let opened = inbox.open(DesktopInboxCompletionRequestDto::new(&token));
    assert!(!opened.ok);
    assert_eq!(opened.document_id, None);
    assert!(!opened.retryable);
    assert!(
        !inbox
            .complete(DesktopInboxCompletionRequestDto::new(&token))
            .ok
    );
    assert_eq!(profile.metadata(), before_metadata);
    assert_eq!(snapshot(&profile.0), before);
}

#[test]
fn unknown_open_token_is_safe_and_does_not_create_storage() {
    let profile = Profile::new();
    let inbox = DesktopInboxRuntime::new(profile.0.clone());
    let response = inbox.open(DesktopInboxCompletionRequestDto::new("unknown"));
    assert!(!response.ok);
    assert_eq!(response.document_id, None);
    assert!(!response.retryable);
    assert_eq!(fs::read_dir(&profile.0).unwrap().count(), 0);
}

#[test]
fn inbox_refresh_reads_the_latest_first_line_without_rewriting_capture_metadata_or_history() {
    use cabinet_desktop_shell::{
        DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    };
    let profile = Profile::new();
    profile.capture("# 변경 전\n본문");
    let inbox = DesktopInboxRuntime::new(profile.0.clone());
    let original = page(&inbox);
    let metadata = profile.metadata();
    let doc = metadata[0].facts().document_id();
    let version =
        LocalCurrentDocumentVersionPointer::new(profile.0.join(LOCAL_DOCUMENT_POINTER_ROOT))
            .load_current_version(&workspace(), doc)
            .unwrap()
            .unwrap();
    let updated = DesktopDocumentMutationRuntime::new(profile.0.clone(), 65_536)
        .unwrap()
        .execute(DesktopDocumentMutationRequestDto::Update {
            operation_id: "inbox-title-change".into(),
            workspace_id: workspace().as_str().into(),
            document_id: doc.as_str().into(),
            expected_current_version_id: version.as_str().into(),
            body: "# 변경 후\n새 본문".into(),
            author: "local-user".into(),
            summary: "synthetic title change".into(),
        });
    assert!(updated.ok, "{updated:?}");
    let before = snapshot(&profile.0);
    let refreshed = page(&inbox);
    assert_eq!(refreshed.items[0].title, "변경 후");
    assert_eq!(
        refreshed.items[0].completion_token,
        original.items[0].completion_token
    );
    assert!(
        inbox
            .open(DesktopInboxCompletionRequestDto::new(
                &original.items[0].completion_token
            ))
            .ok
    );
    assert_eq!(profile.metadata(), metadata);
    assert_eq!(snapshot(&profile.0), before);
}

#[test]
fn open_defers_under_workspace_or_store_replacement_and_retries_the_same_token_without_writes() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let profile = Profile::new();
    profile.capture("# 競合 검증\n보존");
    let inbox = DesktopInboxRuntime::new(profile.0.clone());
    let token = page(&inbox).items[0].completion_token.clone();
    let before = snapshot(&profile.0);
    let claims = LocalWorkspaceMutationClaim::new(profile.0.clone());
    let check_blocked = || {
        let result = inbox.open(DesktopInboxCompletionRequestDto::new(&token));
        assert!(!result.ok && result.retryable);
        assert_eq!(result.document_id, None);
    };
    {
        let _lease = claims.acquire(&workspace()).unwrap();
        check_blocked();
    }
    {
        let _lease = claims.acquire_store_exclusive().unwrap();
        check_blocked();
    }
    assert!(inbox.open(DesktopInboxCompletionRequestDto::new(&token)).ok);
    assert_eq!(snapshot(&profile.0), before);
}
