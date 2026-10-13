# Task 020. Graph 로컬·전체 모드 Route 일치

## 1. Task Purpose
- [x] Graph segmented control의 표시 mode, native query와 route state를 하나의 계약으로 맞춘다.
- [x] `GRAPH-002`~`GRAPH-004`의 직접 진입 global/문서 진입 local/사용자 전환을 안정화한다.
- [x] 메뉴 이동 후 복귀해도 사용자가 선택한 Graph mode가 route에서 재현되게 한다.

## 2. Current Context
- [x] Graph 직접 진입과 Document-origin 진입 route는 각각 Global/Local을 가진다.
- [x] Graph 화면의 로컬/전체 버튼은 query patch만 바꾸므로 route scope와 불일치할 수 있다.
- [x] local center는 현재 selection 또는 recent current document에서 안전하게 결정할 수 있다.

## 3. Scope
### Included
- [x] local/global scope route intent를 순수 함수로 정의한다.
- [x] Graph mode control을 route transition callback에 연결한다.
- [x] local center 보존과 global center 제거를 테스트한다.
### Excluded
- [x] Graph projection schema와 renderer를 변경하지 않는다.
- [x] depth/direction/node-kind filter는 기존 query contract를 유지한다.
- [x] 외부 링크 실행 action은 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] Local intent는 center document와 selection을 보존한다.
- [x] Global intent는 route center를 제거하고 workspace global query를 유도한다.
### Functional Unit 2
- [x] segmented control은 query patch가 아니라 scope route callback을 호출한다.
- [x] route effect가 commit된 뒤 기존 effect가 올바른 native query를 실행한다.

## 5. Architecture Notes
- [x] route intent는 desktop adapter의 순수 policy로 두고 Graph domain에 UI route를 넣지 않는다.
- [x] query 실행은 기존 client/port boundary를 유지한다.
- [x] 내부 document identity는 callback data로만 전달하고 화면 text에 노출하지 않는다.

## 6. Configuration Rules
- [x] 설정과 환경 값 변경이 없다.

## 7. Logging Requirements
- [x] 로그 변경이 없다.

## 8. State Machine Requirements
- [x] 기존 route `Stable -> TransitionRequested -> Stable` 전이를 사용한다.
- [x] scope boolean을 별도로 추가하지 않는다.

## 9. TDD Plan
- [x] route intent와 mode control callback 실패 테스트를 먼저 작성하고 실패를 확인했다.
- [x] 최소 구현 후 focused와 전체 desktop 회귀를 실행했다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] scope intent와 UI callback을 구현한다.
- [x] composition root에서 route request에 연결한다.
- [x] 관련 테스트를 실행한다.

## 11. Validation Checklist
- [x] Local route와 query는 같은 center를 사용한다.
- [x] Global route와 query는 center 없는 workspace 범위를 사용한다.
- [x] 로컬/전체 버튼이 route callback을 정확히 전달한다.
- [x] 내부 identity는 visible text에 나타나지 않는다.

## 12. Completion Report
- [x] `createDesktopGraphScopeIntent`가 Local route의 center/selection을 보존하고 Global route에서 center를 제거한다.
- [x] Graph scope 버튼은 `onGraphScopeChange`를 통해 route controller로 이동하고 route effect가 native query scope를 결정한다.
- [x] focused 44/44, desktop asset build와 전체 desktop 478/478가 통과했다.
- [x] 변경 파일 `git diff --check`가 통과했다.

## 13. Next Task Decision Hook
- [x] `GRAPH-011`~`GRAPH-012`의 attachment node action 공백을 다음 작업으로 선정한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
