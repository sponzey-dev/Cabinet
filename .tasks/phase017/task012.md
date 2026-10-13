# 작업 012: Canvas 저장·관계·복구 정합성
Status: Completed

## 목표와 범위
- [x] Canvas create/read/update/archive and corruption-recovery lifecycle은 explicit expected revision, validation, stable error and idempotent persistence rules를 지킨다; archive is terminal, not a user-visible restore flow.
- [x] document/asset/text nodes, edges, geometry, viewport와 revision은 restart 뒤 같은 Canvas snapshot을 이룬다.
- [x] stale/invalid commands는 durable state를 변경하지 않고 shared asset/document ownership을 침범하지 않는다.
- [x] deleted/missing targets are rendered as bounded unavailable references rather than resurrected documents/assets.
- 제외: UI redesign/사람 GUI 승인, collaborative Canvas, 신규 node/provider 종류, 다른 플랫폼 및 package release sign-off.

## 방법 선택
- 현재 순간: Phase 4 task011에서 Graph document/relation authority와 shared asset identity 경계를 current source에서 확인했다. Canvas lifecycle은 repository, mutation usecase, graph projection, viewport/revision stores와 UI controller에 걸쳐 있다.
- 대상 언어·실행 단위: canvas domain/usecase, durable canvas/graph repository adapters, desktop Canvas runtime/transport/controller and synthetic restart workflows.
- 지배적 위험: Canvas node/edge/geometry/viewport가 서로 다른 revision에 durable되거나 invalid command가 document/asset source of truth를 변경할 수 있다.
- 선택한 방법론·패턴: `source.md`와 existing mutation/performance/restart tests를 매핑하고 current-authority fakes로 stale/invalid RED를 재현한다. 필요한 저장/viewport boundary만 최소 수정하며 domain/usecase는 Tauri/React/filesystem에 의존하지 않는다.
- 검증 근거·종료 기준: stale/invalid no-write, revision-guarded mutation/restore, restart node/edge/geometry/viewport consistency, missing-target safe rendering, shared asset/reference ownership and bounded-query assertions pass.

## 검증
- [x] RED/BASELINE: repository/state transitions, current Canvas catalog, graph projection and viewport revision boundaries were mapped. Archive is terminal; corrupt-record recovery is a separate recovery workflow.
- [x] GREEN: focused current-source lifecycle, stale/invalid, recovery, target-ownership and restart suites pass; no missing behavior/assertion gap required code change.
- [x] REFACTOR: no production change; storage adapters and usecase ports remain explicit.
- [x] DOCS: update `PROJECT.md` REQ-10, Canvas/usecase/adapter source indexes, README/ROADMAP/SCHEDULE evidence.
- [x] REVIEW: targeted suites 116/116 PASS, including restart readback and 2,000-node/4,000-edge viewport p95 assertion; `git diff --check` PASS.

## 결과
- 변경: production behavior unchanged; current Canvas domain/usecase/adapter/native/UI evidence and source/document indexes updated.
- 테스트: domain 5/5, usecase 35/35, adapter 12/12, native runtime/catalog/performance 13/13, desktop UI/controller/transport/renderer 51/51; total 116/116 PASS. Coverage includes explicit lifecycle/revision guards, stale/invalid no-write, durable revision/geometry/nodes/edges/targets/viewport, latest-valid-revision recovery, missing/deleted target state, Graph relation removal on archive, shared data ownership, and bounded 2k-node/4k-edge viewport query.
- 문서: `PROJECT.md` REQ-10, `crates/cabinet-domain/src/source.md`, `crates/cabinet-usecases/src/source.md`, `crates/cabinet-adapters/src/source.md`, `apps/desktop/src-tauri/source.md`, `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`, README, ROADMAP, SCHEDULE, `.tasks/state.md`, `.tasks/context.md`.
- 위험/다음: evidence is focused synthetic current-source/runtime coverage, not human GUI or fresh app/DMG acceptance. Phase 6 task013 audits indexed current-only search and existing opt-in REST read/search freshness/performance.
