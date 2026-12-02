# 작업 015: Canvas text edit packaged readiness diagnosis
Status: Completed

## 목표와 범위
- [x] fresh packaged UI initial이 멈춘 CanvasTextEdit의 exact readiness or state-contract failure를 재현했다.
- [x] Canvas visible state와 text mutation readiness가 의도적으로 다른지 판별하고 smoke readiness defect를 수정했다.
- 제외: Backup contract 재수정, timeout 증가, Canvas 기능 확대, user GUI acceptance.

## 방법 선택
- 현재 순간: task014 artifact는 BackupCreate를 통과했으나 `PHASE017_PACKAGED_UI_CANVAS_TEXT_EDIT_FAILED`에서 멈췄다. `packaged_ui_smoke.ts`에는 기존 uncommitted Canvas readiness 변경이 있다.
- 대상 언어·실행 단위: packaged UI smoke TypeScript boundary, Canvas presentation/controller contracts, current fresh app evidence.
- 지배적 위험: visible Canvas를 mutation-ready로 오인하거나 기존 user-owned smoke 변경을 되돌려 실패를 가리는 것.
- 선택한 방법론·패턴: characterization/reproduction; current state attributes and action enabled guard before any minimal fix.
- 검증 근거·종료 기준: deterministic test/evidence identifies whether the marker, action, revision, or Canvas state is the first false condition.

## 검증
- [x] RED: missing `isCanvasTextEditActionReady` export made the focused smoke test fail before implementation.
- [x] GREEN: Canvas `Ready`, durable revision and the scoped enabled edit action are required before click; focused smoke test passed (34).
- [x] REFACTOR: reused the existing Canvas mutation readiness predicate without widening the wait bound.
- [x] DOCS: `apps/desktop/src/source.md`, `apps/desktop/tests/source.md` reflect the scoped action readiness contract.
- [x] REVIEW: existing user smoke edits were preserved; no document body, filesystem path, or internal identifier was added to evidence.

## 결과
- 변경: packaged smoke waits for the newly created text card's enabled edit action after durable revision readiness.
- 테스트: `packaged_ui_smoke_tests.ts` PASS (34); fresh unsigned build PASS; packaged UI initial PASS (200 samples, p95 40ms, error 0); restart PASS.
- 문서: `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`
- 위험/다음: Phase 4 aggregate performance/security gate evidence remains.
