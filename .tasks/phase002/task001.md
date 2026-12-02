# Task 001. 패키지 첨부 증거 계약을 구조화하고 허위 완료를 차단한다

## 1. Task Purpose

- [x] 누적 action/readback 숫자와 단일 boolean만으로 첨부 워크플로가 완료 처리되는 문제를 제거한다.
- [x] `plan.md` Phase 0과 `ATT-001`, `OPS-001`의 신뢰 가능한 패키지 증거 기반을 만든다.
- [x] 완료 후에는 첨부 import, 현재 프로세스 durable readback, 문서 화면 readback, restart readback이 각각 명시되어야만 보고서가 통과한다.

## 2. Current Context

- [x] 현재 UI smoke는 실제 화면 동작을 일부 수행하지만 `documentAttachmentWorkflowVerified`와 `durableReadbackCount`를 최종 검증에 사용한다.
- [x] 네이티브 검증기는 readback 종류를 구분하지 않아 다른 화면 readback 수로 첨부 증거 부족을 상쇄할 수 있다.
- [x] 외부 runner도 출력의 boolean과 총계만 검사하고 증거별 marker를 요구하지 않는다.
- [x] 이전 태스크는 없으며, 이 태스크는 Phase 0의 첫 실행 단위다.
- [x] `.tasks/`는 Git 추적 대상이 아니지만 태스크 진행 기록은 로컬 운영 증거로 유지한다.

## 3. Scope

### Included

- [x] 구조화된 첨부 증거 DTO에 import completion, current durable readback, document-surface readback, restart readback을 정의한다.
- [x] 네이티브 보고서 validator가 각 증거를 독립적으로 검증하고 안정적인 비민감 오류 코드를 반환하게 한다.
- [x] 외부 packaged smoke runner가 동일한 출력 marker를 독립적으로 검증하게 한다.

### Excluded

- [x] 실제 두 번째 프로세스를 시작해 restart readback을 생성하는 기능은 후속 태스크로 넘긴다.
- [x] 첨부 UI 및 네이티브 import 구현은 변경하지 않는다.
- [x] 그래프 증거 계약과 스크린샷 baseline은 후속 Phase 0 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1. 구조화된 첨부 증거

- [x] 첨부 증거 입력은 네 개의 명시적 boolean과 기존 workflow summary를 포함한다.
- [x] 출력은 검증 가능한 보고서 필드이며 파일명, 경로, asset ID, document ID를 포함하지 않는다.
- [x] 네 증거가 모두 true이면 증거 계약이 성공한다.
- [x] 한 증거라도 false이면 해당 단계의 안정적인 오류 코드로 실패한다.

### Functional Unit 2. 네이티브 validator

- [x] 입력은 immutable `PackagedUiSmokeReport`다.
- [x] 출력은 `Ok` 또는 증거 단계별 `PackagedUiSmokeErrorCode`다.
- [x] 기존 완전한 보고서는 새 증거를 명시했을 때만 성공한다.
- [x] 높은 action/readback 총계로 누락된 첨부 증거를 대체할 수 없다.

### Functional Unit 3. 외부 runner validator

- [x] 입력은 패키지 프로세스의 제한된 key/value stdout과 exit code다.
- [x] 출력은 성공 결과 또는 단계별 비민감 오류 코드다.
- [x] 모든 첨부 marker가 true일 때만 성공한다.
- [x] marker 누락, false, malformed 값은 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 데스크톱 command adapter의 smoke-report DTO와 release runner 경계다.
- [x] 도메인과 제품 유스케이스는 변경하지 않는다.
- [x] UI smoke가 증거를 생성하고 네이티브/외부 validator가 검증하며 의존 방향은 제품 핵심 안쪽으로 들어가지 않는다.
- [x] 파일시스템 접근은 runner의 임시 profile/evidence adapter에만 남긴다.
- [x] 구조화된 증거는 별도 DTO 필드로 전달하고 전역 상태를 사용하지 않는다.
- [x] 사용자 데이터나 내부 identity를 증거 DTO에 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값은 읽거나 변경하지 않는다.
- [x] validator는 입력 보고서만으로 결정하는 순수 함수로 유지한다.
- [x] runner 설정은 기존 명시적 함수 인자를 유지한다.
- [x] 프로세스 중간 환경 삽입 및 동적 설정 변경을 추가하지 않는다.
- [x] 테스트는 명시적 report/output fixture를 생성한다.

## 7. Logging Requirements

### Product Log

- [x] 기존 stable error code 출력만 사용하고 사용자 데이터 필드를 추가하지 않는다.
- [x] 첨부 증거 누락을 단계별 오류 코드로 구분한다.
- [x] 파일명, 경로, 문서 본문, asset/document identity를 출력하지 않는다.

### Field Debug Log

- [x] 이번 태스크에는 Field Debug Log를 추가하지 않는다.
- [x] 활성화 조건과 보존 정책 변경이 없음을 검증한다.
- [x] 마스킹 대상 데이터 자체를 보고서에 넣지 않는다.
- [x] 기존 기본 비활성 정책을 유지한다.

### Development Log

- [x] 별도 Development Log를 추가하지 않고 테스트 assertion으로 결과를 검증한다.
- [x] 프로덕션 출력에 테스트 fixture 상세를 포함하지 않는다.
- [x] 임시 진단 출력이 생기면 완료 전에 제거한다.

## 8. State Machine Requirements

- [x] 제품 상태머신 변경은 필요하지 않다.
- [x] 패키지 journey의 `Verifying` 단계가 구조화된 증거 검증을 수행하도록 계약한다.
- [x] 증거 누락은 `Failed` terminal로 전이한다.
- [x] 모든 증거가 확인된 경우에만 `Reporting -> Passed` 전이를 허용한다.
- [x] 누적 숫자 기반의 암묵적 상태 판정을 금지한다.
- [x] 실패 결과는 안정적인 단계별 error code를 가진다.
- [x] validator 순수 함수 테스트로 전이를 검증한다.

## 9. TDD Plan

- [x] restart readback marker가 없는 기존 성공 fixture를 실패시키는 테스트를 먼저 작성한다.
- [x] import completion, current durable readback, document-surface readback 각각이 false인 테스트를 작성한다.
- [x] 모든 marker가 true인 정상 테스트를 작성한다.
- [x] marker 누락과 malformed runner 출력 테스트를 작성한다.
- [x] 누적 readback 경계값이 커도 marker 누락을 상쇄하지 못하는 테스트를 작성한다.
- [x] 외부 의존성은 필요하지 않으며 validator를 순수 입력으로 테스트한다.
- [x] 설정 값 전달 변경이 없음을 fixture 생성 방식으로 검증한다.
- [x] 오류 출력에 민감 정보가 없는지 정규식으로 검증한다.
- [x] `Verifying -> Failed/Reporting` 판정을 validator 테스트로 검증한다.
- [x] 테스트를 통과하는 최소 필드와 검증 분기만 구현한다.
- [x] 중복 marker 검증을 작은 helper로 정리한 뒤 전체 테스트를 재실행한다.

## 10. Implementation Checklist

- [x] 네이티브와 runner 실패 테스트를 먼저 작성한다.
- [x] 기존 구현에서 테스트가 실패하는 것을 확인한다.
- [x] 보고서 DTO, 오류 코드, validator의 최소 구현을 작성한다.
- [x] smoke UI report payload와 native stdout marker를 연결한다.
- [x] runner parser와 evidence artifact를 같은 계약으로 갱신한다.
- [x] 외부 접근이 adapter 경계에만 남는지 확인한다.
- [x] 설정 및 환경 접근이 추가되지 않았는지 확인한다.
- [x] Product 오류 출력이 비민감인지 확인한다.
- [x] 중복 검증 코드를 해당 계층 내부 helper로 정리한다.
- [x] 관련 TypeScript, JavaScript, Rust 테스트를 모두 실행한다.

## 11. Validation Checklist

- [x] 네 개 첨부 증거 중 하나라도 누락되면 실패한다.
- [x] 모든 증거와 기존 필수 조건이 충족되면 성공한다.
- [x] 높은 action/readback 총계가 증거 누락을 상쇄하지 못한다.
- [x] 도메인 계층은 외부 프레임워크에 의존하지 않는다.
- [x] 변경된 validator는 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값의 조회, 재삽입, 변경이 추가되지 않는다.
- [x] 플랫폼/process 출력 파싱은 경계 계층에만 있다.
- [x] 오류 코드에 민감 정보가 없다.
- [x] Development Log가 프로덕션 기본 동작에 추가되지 않는다.
- [x] 패키지 증거 판정이 명시적 검증 상태로 표현된다.
- [x] 구조 정리와 기능 변경을 구분해 기록한다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
- [x] 생성하거나 수정한 파일을 기록한다.
- [x] 실행한 테스트 명령과 결과를 기록한다.
- [x] 검증한 항목을 기록한다.
- [x] 남은 위험 요소를 기록한다.
- [x] 후속 태스크에서 실제 restart readback 생성이 필요함을 기록한다.

### 완료 결과

- `PackagedUiSmokeReport`에 import 완료, 현재 durable readback, 문서 화면 readback, restart readback 증거를 각각 추가했다.
- 네이티브 validator와 외부 runner가 각 증거를 독립적으로 검사하고 `PHASE015_PACKAGED_UI_ATTACHMENT_*_MISSING` 오류를 반환하게 했다.
- UI smoke는 실제 현재 프로세스에서 확인한 세 증거만 true로 보고하고, 아직 수행하지 않은 restart readback은 false로 보고한다.
- 누적 action/readback 수가 999여도 restart 증거가 false이면 실패하는 회귀 테스트를 추가했다.

### 변경 파일

- `apps/desktop/src/packaged_ui_smoke.ts`
- `apps/desktop/src-tauri/src/lib.rs`
- `apps/desktop/src-tauri/src/main.rs`
- `apps/desktop/src-tauri/tests/packaged_ui_smoke_contract.rs`
- 당시 packaged UI smoke runner와 테스트 파일(현재 정리 정책에 따라 삭제됨)
- `.tasks/task001.md`

### 테스트 결과

- RED: runner 7개 중 1개 실패. 누적 수치가 높을 때 restart 증거 없이 통과함을 확인했다.
- RED: native contract compile 실패. 구조화 첨부 필드와 오류 variant가 없음을 확인했다.
- GREEN: 당시 packaged UI smoke runner 테스트 8개가 통과했다.
- GREEN: `node --experimental-strip-types --test apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/tauri_asset_import_transport_tests.ts apps/desktop/tests/desktop_asset_controller_tests.ts` - 33 passed.
- GREEN: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test packaged_ui_smoke_contract` - 19 passed.
- GREEN after formatting correction: `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check`를 재실행 대상으로 남기지 않고 즉시 검증한다.

### 검증과 남은 위험

- 오류 코드는 단계명만 포함하며 파일명, 경로, 문서 본문, identity를 포함하지 않는다.
- 환경 조회나 설정 변경을 추가하지 않았다.
- 제품 도메인/유스케이스는 변경하지 않았다.
- 현재 패키지 스모크는 restart 증거를 생성하지 못하므로 의도적으로 최종 통과할 수 없다.
- 다음 태스크는 같은 clean profile을 유지한 두 번째 프로세스에서 첨부를 다시 조회하고 최종 증거를 결합해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 이 태스크만으로 최종 목표에 도달하지 않음을 기록한다.
- [x] 남은 Phase 0 목표를 정리한다.
- [x] 실제 clean-profile restart readback 생성과 검증을 다음 우선순위로 평가한다.
- [x] 다음 태스크를 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크에 테스트와 검증을 포함한다.
- [x] `AGENTS.md` 충돌 여부를 확인한다.
- [x] 다음 파일 번호를 연속으로 결정한다.
- [x] 필요한 경우 `task002.md`를 생성한다.
- [x] 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] restart 자동화가 외부 권한이나 사용자 조작 없이는 검증 불가능하면 보고한다.
- [ ] 필수 입력 또는 안전한 증거 계약이 불명확하면 중지한다.
- [ ] `AGENTS.md`와 충돌하는 구현이 필요하면 중지한다.
- [ ] 관련 테스트 환경이 없어 validator 결과를 확인할 수 없으면 중지한다.
- [ ] 기존 smoke 구조가 조사 결과와 달라 범위 재설계가 필요하면 중지한다.
- [ ] 사용자 결정이 필요한 제품 동작이 발생하면 중지한다.
