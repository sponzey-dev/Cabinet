# Task 074. Restore recovery presentation state and safe retry actions

## 1. Task Purpose
- [x] 복원 실패를 Conflict, BlockedMissingAsset, RecoveryRequired, Failed로 구분한다.
- [x] `.tasks/plan.md` Phase 4 recovery와 Phase 5 사용자 action 계약을 연결한다.
- [x] 완료 후 recovery retry는 새 복원이 아니라 동일 operation의 미완료 projection/readback을 재개한다.

## 2. Current Context
- [x] Task 073은 authoritative preview/apply의 missing asset preflight와 stable error를 완성했다.
- [x] desktop entry의 기존 오류 덮어쓰기를 확인했다.
- [x] apply callback의 operation identity 손실을 확인했다.
- [x] preview UI의 missing/recovery 표현 누락을 확인했다.

## 3. Scope
### Included
- [x] pure restore presentation state와 typed transition/error mapping을 정의한다.
- [x] desktop entry가 operation identity를 apply/recovery 동안 보존하고 conflict refresh를 제공하게 한다.
- [x] workbench가 missing asset, conflict, recovery required를 서로 다른 한국어 메시지와 action으로 표시하게 한다.
### Excluded
- [x] missing asset 파일 재연결 picker는 후속 태스크로 넘긴다.
- [x] restore Product Log sink 확장은 후속 core/runtime 태스크로 넘긴다.
- [x] packaged browser smoke와 성능 benchmark는 후속 release task로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 preview/apply/error event이고 출력은 단일 tagged restore UI state다.
- [x] conflict, missing dependency, repair required와 일반 failure를 안정적인 상태로 변환한다.
- [x] 허용되지 않은 transition은 상태를 성공으로 바꾸지 않는다.
### Functional Unit 2
- [x] 최초 apply에서 operation ID를 한 번 생성하고 RecoveryRequired retry에서 재사용한다.
- [x] conflict action은 authoritative preview를 다시 읽어 expected current를 갱신한다.
- [x] 성공 readback 뒤에만 Applied로 전이한다.
### Functional Unit 3
- [x] missing asset label은 복원 차단 설명에만 표시하고 내부 asset ID/path는 표시하지 않는다.
- [x] Conflict는 `미리보기 새로고침`, RecoveryRequired는 `복구 계속` action을 노출한다.
- [x] aria/status/error text는 한국어 catalog에서 공급한다.

## 5. Architecture Notes
- [x] 상태와 오류 분류는 pure presentation module에 둔다.
- [x] Tauri 오류 객체 해석은 desktop entry에서 수행하고 React는 tagged state만 렌더링한다.
- [x] operation ID 생성은 composition root source를 사용하되 state에 명시적으로 보존한다.
- [x] UI가 복원 conflict 규칙이나 asset availability를 재계산하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수와 설정 파일을 추가하지 않는다.
- [x] runtime 중 retry policy 또는 operation source를 변경하지 않는다.
- [x] 사용자 수동 설정 없이 기존 local bootstrap으로 동작한다.

## 7. Logging Requirements
### Product Log
- [x] UI click 로그는 추가하지 않았다.
- [x] missing label, 문서 본문, 내부 token을 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 상태 전이와 operation reuse는 test assertion으로만 검증한다.

## 8. State Machine Requirements
- [x] `Idle -> Previewing -> PreviewReady -> Applying -> Applied` 정상 전이를 정의한다.
- [x] `Previewing|Applying -> Conflict|BlockedMissingAsset|RecoveryRequired|Failed`를 정의한다.
- [x] `Conflict -> Previewing`, `RecoveryRequired -> Applying` recovery transition을 정의한다.
- [x] boolean flag 조합 대신 discriminated union을 사용한다.

## 9. TDD Plan
- [x] pure state transition과 stable error classification RED 테스트를 먼저 작성한다.
- [x] same-operation recovery 및 conflict refresh source/transition 테스트를 작성한다.
- [x] missing/conflict/recovery render와 internal ID 비노출 RED 테스트를 작성한다.
- [x] 기존 preview/apply 성공 및 diff/history UI 회귀를 실행한다.

## 10. Implementation Checklist
- [x] restore presentation state module과 tests를 작성한다.
- [x] desktop entry callbacks와 history state를 typed restore state로 연결한다.
- [x] workbench action/message rendering과 catalog를 갱신한다.
- [x] Node UI/entry/transport tests 33개와 asset build를 실행했다.
- [x] `git diff --check`를 실행했다.

## 11. Validation Checklist
- [x] conflict가 일반 Failed 또는 RecoveryRequired로 오인되지 않는다.
- [x] recovery retry가 최초 operation ID를 재사용한다.
- [x] missing asset apply button은 비활성화되고 label 기반 안내가 표시된다.
- [x] 성공 readback 전 Applied가 표시되지 않는다.
- [x] visible/aria/error에 version token, asset ID, path가 노출되지 않는다.
- [x] 외부 I/O와 error object 접근이 UI component에 들어가지 않는다.

## 12. Completion Report
- [x] 변경 파일: restore presentation module/tests, desktop entry, workbench/tests, 한국어 catalog.
- [x] RED는 모듈 부재로 실패했고 GREEN은 관련 Node 테스트 33개 통과와 asset build 성공으로 확인했다.
- [x] recovery는 같은 operation ID를 재사용하고 conflict는 새 authoritative preview를 요청한다.
- [x] 남은 범위는 restore lifecycle Product Log, startup recovery, 전체 diff confirmation, packaged smoke/성능이다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` Phase 4와 Phase 5 남은 gap을 다시 평가했다.
- [x] primary commit 안전성을 닫기 위해 restore Product Log와 startup recovery를 다음 우선순위로 결정했다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] client error가 stable code/repairRequired를 제공하지 않는다.
- [ ] 동일 operation ID replay를 client command로 보낼 수 없다.
- [ ] UI state를 기존 history state에서 안전하게 분리할 수 없다.
- [ ] AGENTS와 충돌한다.
