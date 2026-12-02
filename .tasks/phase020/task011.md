# 작업 011: Graph 태그 노드와 시각 설정 격리
Status: Completed

## 목표와 범위
- [x] `태그 노드` preference는 Global/Local 기본 비활성이고 current Markdown tag metadata에서 중복 없는 `#tag` non-navigable presentation nodes/edges만 만든다.
- [x] tag-node mode toggle은 canonical graph projection, document count, candidate/filtered count, document selection과 navigation을 바꾸지 않는다.
- [x] label fade는 bounded zoom-aware presentation threshold로만 적용되고 center/selected/neighbors/pinned labels를 숨기지 않는다.
- [x] force percentage는 한 pure bounded mapper로 simulation parameters에 반영하며 invalid preference bundle은 전체 기본값으로 fail-closed, camera/appearance 변경은 topology/layout generation을 바꾸지 않는다.
- 포함: REQ-09 per-mode Graph visual preference defaults/persistence, opt-in tag-node projection, label fade, physical force mapping and source/layout isolation.
- 제외: canonical graph authority/tag parser/safe-query (완료한 Task 009–010), Canvas, UI redesign, performance expansion beyond existing fixtures, actual user data/package/GUI certification.

## 방법 선택
- 현재 순간: Task 009–010 verified Graph authority and safe canonical tags; Task 011 covers presentation-only preferences before Canvas.
- 대상 언어·실행 단위: Rust preference persistence only where required; TypeScript pure preference mapper, tag-node projection and topology/layout generation contracts.
- 지배적 위험: display preferences mutate canonical relations/counts/positions, default activation expands topology unexpectedly, fade hides important labels, force values drift between UI and simulation.
- 선택한 방법론·패턴: inspect preference/query source and test identities; RED→GREEN→REFACTOR only on uncovered contracts; no CSS redesign.
- 검증 근거·종료 기준: per-mode preference roundtrip/migration, default-off behavior, non-navigable tag nodes, bounded fade/force, invalid whole-bundle fallback, no unintended topology/layout generation changes; sync PROJECT REQ-09 and indexes.

## 검증
- [x] BASELINE: preference persistence, tag-node projection, label fade and force mapper owners inspected.
- [x] GREEN: desktop presentation/preference suite 78/78 plus Tauri preference runtime 6/6 passed; the new max-fade center/selected/neighbor/pinned label regression passed 1/1 and is included in the 78-case rerun.
- [x] REFACTOR: no behavior-preserving cleanup was required; no production behavior changed.
- [x] DOCS: owning source/test indexes and PROJECT REQ-09 synchronized.
- [x] REVIEW: preferences affect presentation/simulation only, defaults remain off, bounded pure force mapping and whole-bundle fallback are tested; `git diff --check` is recorded in active state.

## 결과
- 변경: 2026-10-02 current-source preference/tag-node/fade/force behavior was green. Added one Sigma renderer regression ensuring maximum fade never hides center, selected, neighbor or pinned labels. No product behavior changed.
- 테스트: desktop TypeScript 78/78; Tauri preference runtime 6/6 — 84/84 focused cases. Force mapper confirms requested distance weakens attraction; appearance changes do not trigger layout while force changes use the explicit layout generation path.
- 문서: Desktop source/test indexes and PROJECT REQ-09 synchronized. No package receipt.
- 위험/다음: Canvas current-target ownership, durable mutation/catalog and archive/recovery remain in Phase 5; Task 012 covers backend lifecycle.
