# Task 068. Two-history-version compare selection and query wiring

## 1. Task Purpose
- [x] 두 과거 revision을 명시적으로 선택해 비교하는 사용자 흐름을 desktop UI에 연결한다.
- [x] `.tasks/plan.md` Phase 3/5의 version-version compare와 중앙 DiffWorkspace 목표에 기여한다.
- [x] 완료 후 사용자는 내부 version token을 보지 않고 `버전 N` 두 개를 선택해 본문, 제목, 첨부 변경을 비교할 수 있어야 한다.

## 2. Current Context
- [x] core, native, client와 Tauri diff transport는 `compare-document-versions`의 left/right token을 이미 지원한다.
- [x] desktop entry는 current-to-version query만 호출하고 version-version callback이 없다.
- [x] history panel은 각 revision의 현재 문서 비교/복원만 제공하며 두 revision 선택 상태가 없다.
- [x] Task 067에서 cursor 누적 이력과 stable revision label을 연결했으므로 여러 page의 revision도 같은 선택 계약을 사용할 수 있다.

## 3. Scope
### Included
- [x] 최대 두 revision을 관리하는 순수 compare selection transition을 추가한다.
- [x] history row의 선택/해제와 두 버전 비교 실행 action을 추가한다.
- [x] desktop entry가 선택한 left/right token으로 typed version-version query를 보내고 stale 결과를 폐기한다.
### Excluded
- [x] background diff Accepted/Running polling은 후속 태스크로 넘긴다.
- [x] 100개 초과 history virtualization은 후속 태스크로 넘긴다.
- [x] restore 대상 선택과 compare selection을 결합하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] `Idle`, `OneSelected`, `TwoSelected` 상태와 `Toggle`, `Clear` 이벤트를 순수 transition으로 정의한다.
- [x] 같은 revision 재선택은 해제하고 세 번째 선택은 첫 선택을 제거한 뒤 최근 두 개를 유지한다.
- [x] 빈 token, 동일 token 중복, invalid transition은 명시적으로 검증한다.
### Functional Unit 2
- [x] history row는 선택 여부와 순서를 사용자 label로 표시하고 token을 text/aria/title에 노출하지 않는다.
- [x] 두 개가 선택되었을 때만 `선택한 두 버전 비교` action을 활성화한다.
- [x] compare workspace heading은 두 user-facing version label을 모두 표시한다.
### Functional Unit 3
- [x] entry는 left/right 선택을 `compare-document-versions` query에 전달한다.
- [x] document generation과 diff request generation이 바뀐 응답은 현재 diff state를 덮어쓰지 않는다.
- [x] 성공, TooLarge, 실패 mapping은 current-version 흐름과 같은 typed result를 사용한다.

## 5. Architecture Notes
- [x] selection transition은 React와 transport에 의존하지 않는 presentation state module에 둔다.
- [x] React는 callback과 typed state만 사용하고 transport를 직접 호출하지 않는다.
- [x] version token은 client query adapter까지 opaque string으로 전달하며 해석하지 않는다.
- [x] diff 계산과 storage 조회는 기존 usecase/adapter 경계를 재사용한다.

## 6. Configuration Rules
- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] 선택 최대값 2는 UI preference가 아니라 compare 계약의 불변 조건으로 둔다.
- [x] 실행 중 설정 재조회나 동적 변경을 만들지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 정상 선택과 compare click 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 선택 전이와 query payload는 테스트 더블/source contract로만 검증한다.

## 8. State Machine Requirements
- [x] compare selection을 `Idle -> OneSelected -> TwoSelected` 명시적 상태로 구현한다.
- [x] diff request는 request generation으로 latest-request-wins를 보장한다.
- [x] selection과 diff loading을 boolean flag 조합으로 표현하지 않는다.

## 9. TDD Plan
- [x] selection 전이 정상/해제/세 번째 선택/invalid token RED 테스트를 먼저 작성한다.
- [x] row selection, disabled/enabled compare, label 비노출 RED render 테스트를 먼저 작성한다.
- [x] version-version query와 stale guard RED source 계약 테스트를 먼저 작성한다.
- [x] 최소 구현 후 focused, asset build, geometry와 diff check를 실행한다.

## 10. Implementation Checklist
- [x] 테스트를 먼저 추가하고 RED를 확인한다.
- [x] pure selection state와 transition을 구현한다.
- [x] workbench callback/state/action/catalog/CSS를 구현한다.
- [x] entry selection callback과 version-version diff query를 연결한다.
- [x] action manifest와 회귀 검증을 완료한다.

## 11. Validation Checklist
- [x] 선택은 항상 0, 1, 2개 중 하나이며 중복 token이 없다.
- [x] 두 개 선택 전 compare action은 비활성화된다.
- [x] query는 선택 순서대로 left/right token을 전달한다.
- [x] stale query response가 새 문서나 새 compare 결과를 덮어쓰지 않는다.
- [x] user-facing surface에 raw version token이 나타나지 않는다.
- [x] current-version compare와 restore action이 회귀하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 selection/query 상태를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 남은 background diff, virtualization, restore state 범위를 기록한다.

### Verified Result

- 구현: 순수 `Idle/OneSelected/TwoSelected` 전이, 최근 두 revision 선택, row 선택 표시, 두 버전 compare action과 typed left/right query를 연결했다.
- 변경: `document_history_compare_selection.ts`, `react_document_authoring_workbench.ts`, `desktop_entry.ts`, catalog/action manifest/CSS와 관련 테스트를 수정했다.
- RED: selection module, UI action, version-version composition 계약 실패를 확인했다.
- GREEN: focused 23/23 통과, desktop asset build 통과, action geometry 35 runs/134 actions/0 gaps, `git diff --check` 통과.
- 남은 범위: background diff native/client/UI 연결, 100개 초과 history virtualization, restore presentation 상태 분리가 남아 있다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 background diff operation과 history virtualization 중 선행 의존성을 평가한다.
- [x] 실제 결과를 기준으로 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] native/client version-version 계약이 실제로 존재하지 않는다.
- [ ] raw token 노출 없이 action callback을 연결할 수 없다.
- [ ] 테스트/브라우저 환경이 없다.
- [ ] AGENTS와 충돌한다.

