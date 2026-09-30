use std::fs;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cabinet_core::performance::{
    MeasurementEnvironment, PerformanceFixtureProfile, PerformanceReport, PerformanceSample,
    PerformanceTarget,
};
use cabinet_desktop_shell::{
    DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto, DesktopQuickCaptureRequestDto,
    DesktopQuickCaptureRuntime, DesktopQuickCaptureSourceDto, DesktopWorkspaceHomeRuntime,
};

#[test]
fn invalid_quick_capture_input_does_not_create_a_document() {
    let root = TempRoot::new("invalid");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        " \n",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("QUICK_CAPTURE_INVALID_INPUT")
    );
    assert!(!response.retryable);
    assert!(fs::read_dir(&root.path).expect("root").next().is_none());
}

#[test]
fn unicode_quick_capture_saves_without_returning_document_content_or_identity() {
    let root = TempRoot::new("unicode");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# 오늘의 생각\n한글과 emoji ✨를 빠르게 남긴다.",
        DesktopQuickCaptureSourceDto::StatusBar,
    ));

    assert!(response.ok);
    assert_eq!(response.error_code, None);
    assert!(!response.retryable);
    let debug = format!("{response:?}");
    assert!(!debug.contains("오늘의 생각"));
    assert!(!debug.contains("document"));
}

#[test]
fn successful_quick_capture_is_in_home_recent_documents_after_runtime_restart() {
    let root = TempRoot::new("home-recent");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Home shortcut capture\nThis note should be easy to resume.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(response.ok);
    drop(runtime);

    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok, "Home runtime should load the persisted projection");
    let recent = home.data.expect("home data").recent_documents;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].title, "Home shortcut capture");
}

#[test]
fn failed_home_handoff_recovers_same_capture_without_duplicate_recent_entries() {
    let root = TempRoot::new("home-recent-retry");
    let blocker = root.path.join("home-projections");
    fs::write(&blocker, "block Home projection directory creation").expect("blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Retried Home shortcut\nThe Home projection is repaired once storage returns.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );

    let first = runtime.execute(request.clone());
    assert_eq!(
        first.error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    assert!(first.retryable);

    fs::remove_file(blocker).expect("remove projection blocker");
    drop(runtime);
    let resumed_runtime =
        DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("resumed runtime");
    let retry = resumed_runtime.execute(request);
    assert!(
        retry.ok,
        "the same capture operation should resume its handoff"
    );
    drop(resumed_runtime);

    let home = DesktopWorkspaceHomeRuntime::new(root.path.clone()).execute(home_request());
    assert!(home.ok, "Home runtime should load the recovered projection");
    let recent = home.data.expect("home data").recent_documents;
    assert_eq!(recent.len(), 1, "retry must not duplicate the recent entry");
    assert_eq!(recent[0].title, "Retried Home shortcut");
}

#[test]
fn oversized_quick_capture_is_rejected_before_any_write() {
    let root = TempRoot::new("oversized");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        &"x".repeat(65_537),
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("QUICK_CAPTURE_INVALID_INPUT")
    );
    assert!(fs::read_dir(&root.path).expect("root").next().is_none());
}

#[test]
fn projection_commit_recovery_is_exposed_as_retryable_safe_response() {
    let root = TempRoot::new("recovery");
    fs::write(
        root.path.join("current-document-revision-projections"),
        "blocks projection identity directory",
    )
    .expect("projection blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    let response = runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Recovery\nThis must not be reported as saved.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    ));

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    assert!(response.retryable);
}

#[test]
fn failed_capture_keeps_the_draft_and_remains_recovery_required() {
    let root = TempRoot::new("retry-draft");
    let blocker = root.path.join("current-document-revision-projections");
    fs::write(&blocker, "blocks projection identity directory").expect("projection blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Retry\nThe draft must survive the failed save.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );

    assert_eq!(
        runtime.execute(request.clone()).error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
    fs::remove_file(blocker).expect("remove blocker");
    assert_eq!(
        runtime.execute(request).error_code.as_deref(),
        Some("QUICK_CAPTURE_RECOVERY_REQUIRED")
    );
}

#[test]
fn private_quick_capture_capability_loads_and_discards_only_the_pending_draft() {
    let root = TempRoot::new("private-draft");
    fs::write(
        root.path.join("current-document-revision-projections"),
        "blocks projection identity directory",
    )
    .expect("projection blocker");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    assert!(!runtime.load_private_draft().present);
    runtime.execute(DesktopQuickCaptureRequestDto::new(
        "# Recovered\nOnly the capture window may restore this.",
        DesktopQuickCaptureSourceDto::StatusBar,
    ));

    let draft = runtime.load_private_draft();
    assert!(draft.present);
    assert_eq!(
        draft.text.as_deref(),
        Some("# Recovered\nOnly the capture window may restore this.")
    );
    assert!(runtime.discard_draft().ok);
    assert!(!runtime.load_private_draft().present);
}

#[test]
fn private_draft_save_survives_runtime_restart_before_window_close() {
    let root = TempRoot::new("draft-before-close");
    let request = DesktopQuickCaptureRequestDto::new(
        "# Before close\nDraft survives the capture window lifecycle.",
        DesktopQuickCaptureSourceDto::GlobalShortcut,
    );
    let first = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    assert!(first.save_private_draft(request).ok);
    drop(first);

    let second = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");
    assert_eq!(
        second.load_private_draft().text.as_deref(),
        Some("# Before close\nDraft survives the capture window lifecycle.")
    );
}

#[test]
fn durable_quick_capture_success_p95_is_within_three_hundred_milliseconds() {
    const WARM_UP_SAMPLES: usize = 20;
    const MEASURED_SAMPLES: usize = 200;
    let root = TempRoot::new("p95");
    let runtime = DesktopQuickCaptureRuntime::new(root.path.clone(), 65_536).expect("runtime");

    for _ in 0..WARM_UP_SAMPLES {
        assert!(
            runtime
                .execute(DesktopQuickCaptureRequestDto::new(
                    "# Fast capture\ncontent",
                    DesktopQuickCaptureSourceDto::GlobalShortcut,
                ))
                .ok
        );
    }
    let mut samples = Vec::with_capacity(MEASURED_SAMPLES);
    for _ in 0..MEASURED_SAMPLES {
        let started = Instant::now();
        assert!(
            runtime
                .execute(DesktopQuickCaptureRequestDto::new(
                    "# Fast capture\ncontent",
                    DesktopQuickCaptureSourceDto::GlobalShortcut,
                ))
                .ok
        );
        samples.push(PerformanceSample::new(
            PerformanceTarget::CaptureDurableSuccess,
            started.elapsed().as_millis().try_into().unwrap(),
        ));
    }
    let report = PerformanceReport::new(
        PerformanceFixtureProfile::small(),
        MeasurementEnvironment::new(
            "local-quick-capture",
            "warm canonical commit, metadata, handoff and readback",
        ),
        samples,
    );
    assert!(report.passes_ms_goal(PerformanceTarget::CaptureDurableSuccess, 300));
}

fn home_request() -> DesktopLocalCommandRequestDto {
    DesktopLocalCommandRequestDto {
        command_name: "local_workspace_home".to_string(),
        payload: DesktopLocalCommandPayloadDto::WorkspaceHome {
            workspace_id: "workspace-1".to_string(),
            recent_documents: 12,
            favorites: 8,
            tags: 10,
            recent_changes: 14,
            unfinished_items: 6,
        },
    }
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> Self {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-desktop-quick-capture-{label}-{}-{suffix}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp root");
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
