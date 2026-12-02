# 작업 012: Canvas revision lifecycle와 target ownership
Status: Completed

## 목표와 범위
- [x] Canvas node/edge/title/archive mutations require exact expected revision; stale/conflicting and archived mutations do not write.
- [x] document/asset targets are checked against current authoritative owners; missing/deleted targets neither navigate nor reappear through Canvas/Graph relation projection.
- [x] catalog/current selection, archived records, document/asset Graph relations and recovery converge on same durable state after restart.
- 포함: REQ-10 Canvas create/catalog/mutation/archive/recovery, expected-revision guard, safe document/asset targets, Graph relation handoff and restart readback.
- 제외: viewport/debounce/rendered DOM limits/performance (Task 013), new card kinds/conversion/CRM, UI redesign, actual user data, package/RC·사람 GUI certification.

## 방법 선택
- 현재 순간: Phase 5 Graph authority/tags/preferences tasks 009–011 are complete. Existing indexes identify Canvas domain/usecases, durable repositories/projections, Tauri runtime/catalog and desktop controllers/transports.
- 대상 언어·실행 단위: Rust usecase/local adapter/Tauri Canvas composition and TypeScript catalog/mutation controller + typed transport on isolated synthetic documents/assets.
- 지배적 위험: stale revision overwrites newer Canvas, archived Canvas mutates, target identity bypasses current ownership, relation projection disagrees after restart/recovery.
- 선택한 방법론·패턴: inspect Canvas source/index/current test identities and dirty source before rerun; uncovered gaps follow RED→GREEN→REFACTOR. No viewport/render redesign.
- 검증 근거·종료 기준: create/page/select/mutate/archive, stale/no-write, missing/deleted target, Canvas/Graph relation cleanup, recovery and process restart; update source indexes and PROJECT REQ-10 without claiming package evidence.

## 검증
- [x] BASELINE: domain/usecase/adapter/Tauri/desktop Canvas owners and test contracts inspected.
- [x] GREEN: usecase 33/33, adapter 12/12, Tauri runtime/catalog 13/13 and desktop TypeScript 37/37 pass current source.
- [x] REFACTOR: not required; no product or behavior change was needed.
- [x] DOCS: owning source/test indexes and PROJECT REQ-10 synchronized.
- [x] REVIEW: revision authority, target ownership, archive terminal state, Graph handoff and restart readback remain consistent; `git diff --check` to be rerun after documentation sync.

## 결과
- 변경: 테스트 수행과 source/요구사항/계획 상태 기록만; product code unchanged.
- 테스트: usecase 33/33; adapter 12/12; Tauri 13/13; desktop TypeScript 37/37. 총 95/95.
- 문서: source indexes, PROJECT REQ-10, active plan, README, ROADMAP, SCHEDULE and loop state synchronized; no package receipt created.
- 위험/다음: viewport/debounce/rendered DOM bounds and performance are deliberately excluded here and move to Task 013.
