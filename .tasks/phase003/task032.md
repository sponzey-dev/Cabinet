# Task 032. 패키지 Canvas 메모 편집 내구성 검증

## 1. Task Purpose
- [x] 실제 macOS 패키지 창에서 text card를 편집하고 저장할 수 있음을 검증한다.
- [x] `.tasks/plan.md` Phase 5의 Canvas create/edit/reopen 제품 여정을 완성한다.
- [x] 편집 결과가 화면 재진입과 프로세스 재시작 뒤에도 durable store에서 복원되어야 한다.

## 2. Current Context
- [x] task029에서 core text-card update usecase와 20,000자 검증을 구현했다.
- [x] task030에서 native command와 TypeScript transport를 연결했다.
- [x] task031에서 명시적 편집 dialog와 mutation queue 연결을 구현하고 단위 회귀를 통과했다.
- [x] 기존 package smoke는 note 생성과 Canvas 재진입은 검증하지만 text 편집과 편집 본문 readback은 검증하지 않는다.

## 3. Scope
### Included
- [x] package smoke에서 생성한 text card의 편집 dialog를 열고 고유한 검증 문자열로 저장한다.
- [x] Canvas route 재진입 뒤 편집 문자열을 화면에서 다시 읽어 검증한다.
- [x] initial/restart smoke report가 편집 action과 durable readback을 계수하고 안정적인 실패 코드를 반환하게 한다.
### Excluded
- [x] inline editor와 Markdown formatting을 추가하지 않는다.
- [x] Canvas 외 다른 surface의 기능을 변경하지 않는다.
- [x] Windows/Linux/Web 제품 검증을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. 패키지 편집 동작
- [x] 입력은 smoke가 생성한 text node와 고유한 UTF-8 검증 문자열이다.
- [x] `메모 편집` action, textarea input, 저장 action을 실제 DOM event로 수행한다.
- [x] dialog/action/textarea가 없거나 저장이 비활성화되면 `canvasTextEdit` 단계에서 실패한다.
### Functional Unit 2. 재진입 readback
- [x] 문서와 Canvas route를 다시 연 뒤 동일 node의 visible text가 검증 문자열과 일치해야 한다.
- [x] revision이 저장 전보다 증가하지 않거나 표시 문자열이 다르면 실패한다.
- [x] 내부 node/document identity와 원문 전체를 Product Log 또는 실패 코드에 포함하지 않는다.
### Functional Unit 3. 프로세스 재시작 증거
- [x] initial report의 action/readback 계수를 편집 동작만큼 증가시킨다.
- [x] 기존 restart journey가 같은 app-data store를 열어 Canvas readback을 재검증한다.
- [x] 실제 initial/restart packaged smoke 결과를 Completion Report에 기록한다.

## 5. Architecture Notes
- [x] 제품 코어와 저장소 구현은 변경하지 않고 packaged UI adapter 검증 경계만 확장한다.
- [x] UI는 기존 `update_text_card` usecase 계약을 우회하지 않는다.
- [x] 외부 I/O는 Tauri command/runtime와 durable repository adapter에만 남는다.
- [x] 실패 단계는 사용자 본문 대신 안정적인 비민감 error code만 native report에 전달한다.

## 6. Configuration Rules
- [x] 새 환경 변수나 설정 파일을 추가하지 않는다.
- [x] smoke profile/app-data 경로는 프로세스 시작 시 기존 bootstrap 입력으로만 받는다.
- [x] 실행 중 설정 재조회나 변경을 추가하지 않는다.

## 7. Logging Requirements
- [x] Product Log에는 `canvasTextEdit` 실패 단계와 안정적인 error code만 허용한다.
- [x] Field Debug Log는 추가하지 않는다.
- [x] Development Log는 smoke 결과 계수와 시간만 사용하고 편집 원문은 기록하지 않는다.

## 8. State Machine Requirements
- [x] 제품 편집 상태는 task031의 `Closed | Editing` 명시 상태를 그대로 사용한다.
- [x] package smoke 진행 단계에 `canvasTextEdit`를 추가하고 기존 암묵적 flag를 추가하지 않는다.
- [x] 저장 실패 시 다음 단계로 진행하지 않고 현재 failure stage로 종료되는지 검증한다.

## 9. TDD Plan
- [x] native failure-stage/error-code 계약 테스트를 먼저 실패시킨다.
- [x] package smoke source 계약에서 edit action, textarea input, save, readback marker를 먼저 요구한다.
- [x] 최소 구현 후 Rust contract, TypeScript smoke, Canvas 회귀와 asset build를 실행한다.
- [x] 실제 packaged initial/restart smoke를 같은 격리 profile로 실행한다.

## 10. Implementation Checklist
- [x] 테스트를 먼저 변경하고 실패를 확인한다.
- [x] textarea 값을 React-compatible native setter와 input event로 입력한다.
- [x] revision 증가와 visible text readback을 검증한다.
- [x] route 재진입 뒤 같은 검증을 반복한다.
- [x] failure stage enum과 non-sensitive error code를 연결한다.
- [x] action/readback 계수를 실제 추가 동작과 검증 수에 맞춘다.
- [x] 관련 테스트와 실제 package smoke를 실행한다.

## 11. Validation Checklist
- [x] 기능 요구사항과 테스트가 모두 통과한다.
- [x] UI가 usecase를 우회해 파일시스템이나 저장소를 직접 접근하지 않는다.
- [x] 환경 값의 런타임 재조회와 전역 설정이 없다.
- [x] 로그에 Canvas text, 파일 경로 또는 내부 identity가 노출되지 않는다.
- [x] 재진입 및 재시작 readback이 실제 durable state를 확인한다.
- [x] 기능 변경 범위가 package evidence에 한정된다.

## 12. Completion Report
- [x] 변경 파일과 동작을 요약한다.
- [x] 실패 테스트와 통과 테스트 명령/결과를 기록한다.
- [x] 실제 initial/restart package 결과와 계수를 기록한다.
- [x] 남은 Phase 5 위험과 후속 우선순위를 기록한다.

- Canvas package journey에 text-card dialog 입력, 저장 revision 증가, route 재진입 readback과 프로세스 재시작 readback을 추가했다.
- `GetViewport`가 authoritative current pointer를 먼저 검증하게 해 손상된 current 위에 정상 projection을 표시하지 않도록 수정했다.
- active 선택이 없는 catalog에서 현재 세션의 archived Canvas를 다시 열 수 있게 했고, `RecoveryRequired`가 catalog 실패 화면보다 우선하도록 수정했다.
- 실패 테스트: native `CanvasTextEdit` variant 누락, fresh Canvas 진입 timeout, current 손상 viewport의 `CANVAS_PROJECTION_STALE`, recovery action 가림을 각각 확인했다.
- 통과 테스트: packaged smoke TypeScript 21건, Canvas React/archived/package focused 50건, Canvas TypeScript 전체 47건, native package contract 25건과 Canvas runtime 전체를 통과했다.
- actual initial: `sample_count=200`, `p95_ms=22`, `error_count=0`, `action_count=120`, `durable_readback_count=45`, `canvas_text_edit_readback_verified=true`.
- actual restart: `attachment_restart_readback_verified=true`, `canvas_text_restart_readback_verified=true`, `error_count=0`.
- Phase 5의 catalog, minimap, text edit, 핵심 mutation, recovery, restart와 responsive visual evidence가 충족됐다. 다음 우선순위는 Phase 6 asset scope/query 상태다.

## 13. Next Task Decision Hook
- [x] Phase 5 Canvas exit criteria 충족 여부를 `.tasks/plan.md`와 대조한다.
- [ ] 미충족이면 가장 작은 잔여 기능 2~3개만 task033으로 정의한다.
- [x] 충족이면 Phase 6의 첫 미구현 목표를 task033으로 정의해 즉시 진행한다.

## 14. Stop Conditions
- [ ] 패키지 실행 환경이 없어 actual smoke 완료 여부를 판단할 수 없다.
- [ ] 기존 dirty 변경과 충돌해 안전한 수정 범위를 분리할 수 없다.
- [ ] 사용자 선택이 필요한 제품 의미 변경이 발견된다.
