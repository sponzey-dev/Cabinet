use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_desktop_shell::{
    DesktopInboxCompletionRequestDto, DesktopInboxQueryRequestDto, DesktopInboxRuntime,
    DesktopQuickCaptureRequestDto, DesktopQuickCaptureRuntime, DesktopQuickCaptureSourceDto,
};

#[test]
fn inbox_rejects_unknown_status_without_exposing_metadata() {
    let root = test_root();
    let response = DesktopInboxRuntime::new(root.clone())
        .execute(DesktopInboxQueryRequestDto::new(None, Some("unknown"), 20));
    assert!(!response.ok);
    assert_eq!(response.error_code.as_deref(), Some("INBOX_INVALID_INPUT"));
    assert!(response.items.is_empty());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn empty_inbox_returns_a_safe_empty_page() {
    let root = test_root();
    let response = DesktopInboxRuntime::new(root.clone())
        .execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    assert!(response.ok);
    assert!(response.items.is_empty());
    assert_eq!(response.next_cursor, None);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn opaque_completion_token_is_idempotent_without_exposing_document_identity() {
    let root = test_root();
    let capture = DesktopQuickCaptureRuntime::new(root.clone(), 65_536).unwrap();
    assert!(
        capture
            .execute(DesktopQuickCaptureRequestDto::new(
                "capture",
                DesktopQuickCaptureSourceDto::GlobalShortcut
            ))
            .ok
    );
    let inbox = DesktopInboxRuntime::new(root.clone());
    let page = inbox.execute(DesktopInboxQueryRequestDto::new(None, Some("pending"), 20));
    let token = page.items[0].completion_token.clone();
    assert!(!token.contains("document-"));
    let completed = inbox.complete(DesktopInboxCompletionRequestDto::new(&token));
    assert!(completed.ok, "{completed:?}");
    assert!(
        inbox
            .complete(DesktopInboxCompletionRequestDto::new(&token))
            .ok
    );
    let _ = fs::remove_dir_all(root);
}

fn test_root() -> std::path::PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "cabinet-inbox-runtime-{}-{suffix}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    root
}
