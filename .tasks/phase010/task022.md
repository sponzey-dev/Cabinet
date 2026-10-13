# 작업 022: Inbox query desktop runtime
Status: Completed

## 목표와 범위
- [x] current canonical document와 join된 Inbox metadata page를 safe desktop IPC response로 제공한다.
- [x] malformed input/storage failure/empty page를 focused runtime tests로 증명한다.
- 제외: Inbox route UI, item completion mutation, document body/title/ID transport.

## 방법 선택
- 현재 순간: ListInbox usecase와 local capture metadata store/pointer ports가 구현돼 있으나 desktop composition이 없다.
- 대상 언어·실행 단위: Rust desktop shell runtime and Tauri command boundary.
- 지배적 위험: metadata-only list가 stale/deleted document 또는 internal identity를 노출하는 것.
- 선택한 방법론·패턴: TDD, safe DTO mapper, injected local query ports.
- 검증 근거·종료 기준: current join and safe response mappings pass focused tests.

## 검증
- [x] RED: Inbox runtime imports were absent before implementation.
- [x] GREEN: focused empty-page/invalid-filter runtime tests pass and Tauri command is registered.
- [x] REFACTOR: `DesktopInboxRuntime` delegates to `ListInboxUsecase`.
- [x] DOCS: desktop Tauri source index updated.
- [x] REVIEW: DTO items expose only capture time and status; no metadata identity, title, body or path is mapped.

## 결과
- 변경: safe Inbox runtime, `get_desktop_inbox` command and focused tests.
- 테스트: `cargo test -p cabinet-desktop-shell --test inbox_runtime_tests --locked` -> PASS (2); `cargo check -p cabinet-desktop-shell --locked` -> PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`.
- 위험/다음: minimal Inbox presentation follows.
