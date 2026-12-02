# 작업 010: current 문서 삭제와 재시작 일관성
Status: Completed

## 목표와 범위
- [x] 삭제는 저장 완료 상태와 exact expected current version에서만 실행하며 stale conflict는 current/history/projection을 변경하지 않는다.
- [x] current 문서 삭제 후 document catalog/Graph/recent projection 및 current pointer fan-out이 재시작 뒤 수렴하고 version history는 보존된다.
- [x] fan-out/pointer 정리 실패는 성공으로 표시되지 않고 같은 요청 재시도로 idempotently 복구된다.
- [x] 다른 문서 또는 Canvas가 참조하는 공유 asset association·metadata·원본 bytes는 삭제하지 않는다.
- 제외: history purge, 공유 asset 강제 삭제, UI 시각 재설계, 신규 API, 다른 플랫폼·사람 GUI·clean-machine 인증.

## 방법 선택
- 현재 순간: Phase 2 task005–009에서 current/history 분리, exact expected-current write guard, restore append/recovery 계약이 current source test로 확인됐다.
- 대상 언어·실행 단위: document-delete usecase, current catalog/version pointer/relation projection ports, desktop runtime/shell selection boundary, synthetic profile restart/package probes.
- 지배적 위험: 삭제 projection fan-out 또는 pointer 정리 일부 실패가 stale document를 다시 노출하거나 version history/shared asset을 잘못 지울 수 있다.
- 선택한 방법론·패턴: existing delete contract와 current tests를 먼저 매핑한다. 누락된 observable state를 failing test로 재현하고 최소 경계만 수정하며 history/asset ownership contract는 유지한다.
- 검증 근거·종료 기준: stale conflict zero-write, success current-not-found + history-preserved after process restart, retryable fan-out recovery, other-document/Canvas shared asset bytes preserved; related focused tests and synthetic package/restart gate pass or evidence-based blocker recorded.

## 검증
- [x] RED/BASELINE: current source covers saved-state/identity gating, stale no-write, deletion fan-out retry, pointer removal, current-not-found/history-preserved readback, shared asset ownership, and route/Graph post-delete behavior.
- [x] GREEN: all focused current-source suites passed; no behavior/assertion gap required a production change.
- [x] REFACTOR: no code change; delete usecase, runtime, projection, controller and UI boundaries remain explicit.
- [x] DOCS: `PROJECT.md` REQ-08, desktop/usecase source indexes, README/ROADMAP/SCHEDULE and task context synchronized; artifact receipt documents were not changed.
- [x] REVIEW: targeted Rust/native/UI boundary tests 138/138 PASS, including current binary synthetic process-restart smoke; `git diff --check` PASS.

## 결과
- 변경: production behavior unchanged; current delete/restart evidence and source/document indexes updated.
- 테스트: usecase delete 3/3; desktop native runtime/projection/shared-asset/direct-binary restart suites 26/26; desktop TypeScript presentation/workbench/route/controller/transport/Graph/menu tests 109/109; total 138/138 PASS. Evidence covers expected-version conflict no-write, successful current deletion with history retained, recovery-required fan-out + retry, restart current-not-found, shared object/association/Canvas preservation, title-only confirmation, exact identity clearing and deleted Graph-center closure. The subprocess smoke used a synthetic temporary profile with the current compiled binary; it is not a fresh `.app`/DMG receipt.
- 문서: `PROJECT.md` REQ-08, `crates/cabinet-usecases/src/source.md`, `crates/cabinet-adapters/src/source.md`, `apps/desktop/src-tauri/source.md`, `apps/desktop/tests/source.md`, `apps/desktop/src/source.md`, README, ROADMAP, SCHEDULE, `.tasks/state.md`, `.tasks/context.md`.
- 위험/다음: deletion contract passed at the focused current-source/direct-binary level only. Phase 4 task011 audits current-only Graph catalog/relation/tag/query behavior and restart agreement; no workspace aggregate or human GUI/clean-machine certification.
