# 작업 020: Quick-capture plain-text IPC runtime
Status: Completed

## 목표와 범위
- [x] quick-capture window의 plain-text UTF-8 64KiB input을 existing CaptureNote usecase/runtime에 연결하는 desktop IPC DTO를 만든다.
- [x] empty/oversize/Unicode/save-success/recovery-required response mapping을 focused tests로 증명한다.
- 제외: React editor presentation, Inbox list UI, clipboard background read.

## 방법 선택
- 현재 순간: CaptureNote contracts/local store and native window exist but no desktop runtime or IPC path connects them.
- 대상 언어·실행 단위: Rust desktop shell runtime and Tauri command boundary.
- 지배적 위험: UI DTO in usecase, duplicate current Markdown commit, body/title/ID leakage in logs, invalid input creating a document.
- 선택한 방법론·패턴: explicit DTO mapper to existing CaptureNote coordinator with injected IDs/clock/execution ports; safe error code response only.
- 검증 근거·종료 기준: focused runtime tests prove zero commit for invalid input and exact response classification for success/recovery.

## 검증
- [x] RED: `quick_capture_runtime_tests` imports failed before the DTO/runtime existed.
- [x] GREEN: managed runtime and `execute_desktop_quick_capture` IPC command pass 4 focused tests.
- [x] REFACTOR: `LocalCaptureNoteExecutionRuntime` delegates canonical write/current projection to `LocalCreateDocumentRevisionRuntime`.
- [x] DOCS: adapters and desktop source indexes updated.
- [x] REVIEW: response contains only `ok`, safe error code and retryability; no clipboard read or content/identity output.

## 결과
- 변경: canonical capture execution adapter, managed desktop runtime and Tauri command.
- 테스트: `cargo test -p cabinet-desktop-shell --test quick_capture_runtime_tests --locked` -> PASS (4); `cargo check -p cabinet-desktop-shell --locked` -> PASS.
- 문서: `crates/cabinet-adapters/src/source.md`, `apps/desktop/src-tauri/src/source.md`.
- 위험/다음: React plain-text UI and success/open affordance follow.
