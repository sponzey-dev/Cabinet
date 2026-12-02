# 작업 013: 삭제 UI 확인과 exact-identity refresh
Status: Completed

## 목표와 범위
- [x] unsaved/dirty document에서는 delete request가 비활성이고 saved current만 title-based confirmation을 열 수 있다.
- [x] cancel/failure는 current document와 retry identity를 보존하며, 성공은 matching workspace/document/expected-version만 닫는다.
- [x] 성공 후 Home recent shortcuts와 Graph selection refresh되고 stale completion은 selection을 바꾸지 않는다.
- 제외: layout redesign, OS GUI/package acceptance.

## 방법 선택
- 현재 순간: native delete success/failure guard tests pass. UI state, React workbench, authoring controller and Graph refresh have focused TypeScript tests indexed in `apps/desktop/tests/source.md`.
- 대상 언어·실행 단위: desktop TypeScript state machine, React UI boundary, root controller/route refresh wiring.
- 지배적 위험: stale delete response가 다른 current document를 닫거나, conflict/failure가 current selection을 잃게 할 수 있다.
- 선택한 방법론·패턴: run saved-only UI/render, cancel/retry state, exact identity controller completion and Home/Graph refresh characterization tests; patch only a demonstrated failure.
- 검증 근거·종료 기준: request gating/title confirmation, cancellation/retry identity, matching success close and stale mismatch preservation all pass.

## 검증
- [x] BASELINE: saved-only React gate/dialog, cancel/retry state, exact controller close, route refresh and deleted Graph-center assertions inspected and passed.
- [x] GREEN: no gap found; failed/stale completion retains the current identity, matching success refreshes and closes only that identity.
- [x] REFACTOR: Not required; existing UI state/controller boundaries remain separate.
- [x] DOCS: Not required: public UI behavior and source ownership did not change.
- [x] REVIEW: all 8 targeted current-source Node tests pass; `git diff --check` pending.

## 결과
- 변경: Production source unchanged; existing authoring UI delete state and refresh wiring satisfy saved-only/exact-identity contracts.
- 테스트: Node `--test-name-pattern='delet|deleted'` across delete presentation, React workbench, authoring controller, Graph wiring and Graph refresh contracts -> 8/8 PASS.
- 문서: Not required: no UI behavior or ownership boundary changed; source indexes were accurate.
- 위험/다음: add an actual separate-process current-binary preservation readback before closing Phase 4; a synthetic compiled binary is not a new app/DMG receipt.
