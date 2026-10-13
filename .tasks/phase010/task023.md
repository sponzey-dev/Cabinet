# 작업 023: Inbox minimal presentation
Status: Completed

## 목표와 범위
- [x] Home Inbox summary에서 safe Inbox page를 읽어 캡처 시각과 처리 상태만 표시한다.
- [x] empty/error/load-more UI를 focused contract test로 증명한다.
- 제외: document navigation identity transport, item completion mutation, full Inbox workflows.

## 방법 선택
- 현재 순간: `get_desktop_inbox` safe IPC page가 준비됐다.
- 대상 언어·실행 단위: React presentation and typed Tauri transport.
- 지배적 위험: opaque cursor 또는 internal document metadata가 UI에 노출되는 것.
- 선택한 방법론·패턴: TDD, isolated transport mapper, transient load state.
- 검증 근거·종료 기준: source contract test and bundle build prove safe fields and explicit loading actions.

## 검증
- [x] RED: Inbox presentation contract was absent.
- [x] GREEN: list, empty/error/retry and explicit load-more presentation pass focused contract test.
- [x] REFACTOR: Inbox state remains independent of quick-capture state.
- [x] DOCS: desktop source index updated.
- [x] REVIEW: cursor stays request-only; no document ID/body/title/path is rendered.

## 결과
- 변경: Home Inbox summary, safe page transport use and focused contract test.
- 테스트: `node --test apps/desktop/tests/inbox_surface_contract_tests.ts` -> PASS (1); `node scripts/desktop_asset_builder.mjs` -> PASS.
- 문서: `apps/desktop/src/source.md`.
- 위험/다음: Inbox completion mutation and performance evidence remain.
