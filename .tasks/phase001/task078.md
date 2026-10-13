# Task 078. 대용량 복원 미리보기 승인 차단

## 1. Task Purpose
- [x] 전체 변경 내용을 확인할 수 없는 `TooLarge` 복원 미리보기에서 파괴적 복원 승인을 차단한다.
- [x] `.tasks/plan.md`의 실제 변경 확인, 명시적 상태 전이, 큰 diff 안전성 목표에 기여한다.
- [x] 완료 후 대용량 복원은 별도 typed 상태와 안전한 안내만 표시하고 restore command를 생성하지 않는다.

## 2. Current Context
- [x] Task 077에서 rich diff와 `Confirming` 상태를 연결했다.
- [x] `DocumentDiffView.status === "TooLarge"`여도 현재 presentation은 `PreviewReady`가 되어 사용자가 복원을 승인할 수 있다.
- [x] 동기 diff limit을 늘리면 UI 정지와 300ms 조회 목표 위반 위험이 있으므로 이 태스크에서는 안전 차단을 우선한다.
- [x] bounded async diff와 hunk virtualization은 후속 태스크로 분리한다.

## 3. Scope
### Included
- [x] `BlockedLargeDiff` presentation 상태와 invalid transition 거부를 추가한다.
- [x] 대용량 안내, 첨부 변화 요약, 비활성 복원 action을 한국어 UI로 표시한다.
- [x] entry가 blocked 상태를 실패가 아닌 명시적 비실행 결과로 보존하는 계약을 검증한다.
### Excluded
- [x] diff 계산 제한값을 변경하지 않는다.
- [x] background diff operation과 virtualization을 구현하지 않는다.
- [x] restore usecase와 저장소 write 경로를 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 `TooLarge` diff가 포함된 authoritative preview이고 출력은 `BlockedLargeDiff`다.
- [x] 성공 조건은 confirmation/apply transition이 모두 원래 blocked 상태를 반환하는 것이다.
- [x] missing asset이 함께 있으면 더 구체적인 `BlockedMissingAsset` 상태를 우선한다.
### Functional Unit 2
- [x] 사용자에게 전체 변경 내용을 확인할 수 없어 복원할 수 없다고 설명한다.
- [x] 첨부 diff는 확인 가능한 label만 표시하고 내부 ID와 path는 표시하지 않는다.
- [x] 복원/확인 callback을 연결하지 않고 명시적으로 비활성 action을 표시한다.

## 5. Architecture Notes
- [x] 상태 판정은 pure presentation transition에 둔다.
- [x] UI는 diff size 정책을 재계산하지 않고 typed 상태만 렌더링한다.
- [x] command dispatch는 `Confirming`만 허용하는 기존 entry guard를 유지한다.
- [x] 외부 I/O와 설정 접근을 추가하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] diff limit은 bootstrap/runtime에서 재설정하지 않는다.
- [x] 후속 async 정책도 명시적 policy object 없이는 도입하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] preview 차단은 write lifecycle이 아니므로 새 Product Log를 남기지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 상태 전이와 DOM 계약 테스트로 검증하고 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [x] `Previewing -> PreviewLoadedTooLarge -> BlockedLargeDiff`를 정의한다.
- [x] `BlockedLargeDiff -> ConfirmationRequested`와 `BlockedLargeDiff -> ApplyRequested`는 상태 변화 없이 거부한다.
- [x] `BlockedLargeDiff`에는 operation ID를 만들지 않는다.

## 9. TDD Plan
- [x] TooLarge preview가 blocked 상태가 되는 실패 테스트를 먼저 작성한다.
- [x] confirmation/apply invalid transition 테스트를 작성한다.
- [x] 안내 문구, disabled action, 첨부 label, 내부 token 비노출 렌더 테스트를 작성한다.
- [x] 기존 normal/missing/conflict/recovery 테스트를 함께 실행한다.

## 10. Implementation Checklist
- [x] presentation tests를 RED로 만든다.
- [x] 최소 상태 판정과 UI를 구현한다.
- [x] entry 상태 매핑을 명시적으로 수정한다.
- [x] 관련 Node tests, asset build, diff check를 실행한다.

## 11. Validation Checklist
- [x] TooLarge 상태에서 restore command가 생성되지 않는다.
- [x] missing asset과 large diff 우선순위가 테스트된다.
- [x] 사용자-facing DOM에 내부 ID/path가 없다.
- [x] Product/Field/Development 로그 정책 위반이 없다.
- [x] 도메인과 usecase는 UI 상태에 의존하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 상태 계약을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 남은 async/virtualization 범위를 기록한다.

완료 결과:

- `BlockedLargeDiff`를 추가하고 missing asset 우선, large diff 차단, 일반 preview 허용 순서로 pure transition을 고정했다.
- blocked 상태에서는 confirmation과 apply가 원래 상태를 반환하며 operation ID를 생성하지 않는다.
- React inspector는 전체 변경 내용을 확인할 수 없다는 한국어 안내, 안전한 첨부 label, disabled 검토 action을 렌더링한다. 내부 ID/path는 출력하지 않는다.
- entry history 상태는 blocked preview를 일반 `PreviewReady`나 write 실패와 구분되는 `Blocked`로 보존한다.
- RED 단계에서 TooLarge가 PreviewReady로 통과하고 UI가 활성 검토 버튼을 표시하는 두 실패를 확인했다.
- GREEN 검증: 관련 Node 테스트 33개 통과, desktop asset build 통과, `git diff --check` 통과.
- 남은 범위는 1,000 hunk bounded rendering/keyboard 탐색과 제한을 초과한 diff를 안전하게 계산하는 후속 operation이다.

## 13. Next Task Decision Hook
- [x] Phase 5의 1,000 hunk 탐색과 packaged UX gate를 재평가한다.
- [x] 가장 높은 사용자 영향의 다음 2~3개 기능을 선택한다.
- [x] 다음 태스크를 생성한 뒤 즉시 실행한다.

## 14. Stop Conditions
- [x] authoritative diff가 TooLarge 여부를 전달하지 않는다.
- [x] blocked 상태에서도 command dispatch를 막을 수 없다.
- [x] 테스트 환경에서 presentation 상태를 검증할 수 없다.
