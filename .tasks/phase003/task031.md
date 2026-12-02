# Task 031. Canvas text card 편집 UI

## 1. Task Purpose
- [x] 사용자가 Canvas text card의 내용을 명시적으로 열고 수정하고 저장할 수 있게 한다.
- [x] task030의 native `update_text_card` command를 실제 제품 UI에서 호출한다.
- [x] 저장/취소, validation, archived read-only와 conflict 상태가 기존 Canvas UX에 일관되게 동작해야 한다.

## 2. Current Context
- [x] text card는 현재 본문을 표시하지만 편집 진입 action이 없다.
- [x] Canvas mutation queue는 expected revision과 operation identity를 자동 결합한다.
- [x] archived Canvas에서는 모든 mutation을 막아야 한다.
- [x] rename dialog에 focus 복원과 Escape 처리 패턴이 있다.

## 3. Scope
### Included
- [x] text card에 명확한 `메모 편집` action을 추가한다.
- [x] controlled dialog에서 현재 text를 편집하고 저장/취소한다.
- [x] 저장은 `update_text_card` mutation draft를 dispatch하고 성공 DTO로 화면을 갱신한다.
### Excluded
- [x] inline 편집, CodeMirror와 Markdown preview는 추가하지 않는다.
- [x] 동시 사용자 협업과 서버 conflict merge는 추가하지 않는다.
- [x] text formatting toolbar는 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. 편집 dialog intent
- [x] text node에서만 편집 action을 표시한다.
- [x] dialog 초깃값은 현재 durable display text다.
- [x] archived/mutating/preview 상태에서는 진입 또는 저장을 막는다.
### Functional Unit 2. 저장과 취소
- [x] 빈 값, 변경 없음과 20,000자 초과는 저장하지 않는다.
- [x] 저장은 node identity와 normalized text를 callback으로 전달한다.
- [x] 취소와 Escape는 mutation 없이 dialog를 닫고 focus를 복원한다.

## 5. Architecture Notes
- [x] UI는 text validation feedback과 intent만 담당하며 authoritative validation은 usecase에 남긴다.
- [x] native I/O는 기존 `runCanvasMutation` 경계를 통해서만 수행한다.
- [x] 내부 node identity는 callback/data attribute에만 사용하고 visible text에는 표시하지 않는다.

## 6. TDD and Validation
- [x] React render/interaction 실패 테스트를 먼저 작성한다.
- [x] entry wiring contract에서 `update_text_card` dispatch를 먼저 고정한다.
- [x] archived/invalid/no-change no-dispatch를 검증한다.
- [x] Canvas 전체 TS 회귀와 asset build를 실행한다.

## 7. Completion Report
- [x] `canvas_text_edit_dialog.ts`, Canvas React surface, desktop entry, action manifest와 CSS를 변경했다.
- [x] Canvas TypeScript 테스트 47건과 action/inventory/evidence 테스트 17건이 통과했고 desktop asset build가 통과했다.
- [x] 4,000 node 기준 viewport projection p95 0.263ms, React 준비 p95 6.724ms를 확인했다.
- [x] 실제 패키지 창에서 편집 후 재진입 및 프로세스 재시작 readback은 task032로 넘긴다.

## 8. Next Task Decision Hook
- [x] UI 완료 후 actual packaged create/edit/restart journey를 평가했다.
- [x] Phase 5 exit evidence가 부족하므로 task032를 생성한다.
