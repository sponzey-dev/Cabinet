# Task 012. 첨부 투영 복구 작업 연결

## 1. Task Purpose

- [x] 첨부 UI의 `RecoveryRequired` 상태를 기존 durable projection repair operation에 연결한다.
- [x] `.tasks/plan.md` Phase 1-3의 retry/recovery, projection convergence, `ATT-003`, `OPS-001` 목표에 기여한다.
- [x] 완료 후 사용자가 복구를 실행하고 authoritative readback 뒤 파일별 상태가 완료 또는 복구 필요로 결정되어야 한다.

## 2. Current Context

- [x] Task 010에서 projection warning을 `RecoveryRequired`로 전달하고 Task 011에서 이를 파일별로 표시했다.
- [x] native에는 start/run/status를 가진 durable projection repair state machine과 transport가 이미 존재한다.
- [x] attachment controller와 document panel은 이 repair contract를 아직 호출하지 않는다.
- [x] recovery row의 원래 operation identity와 새 projection repair identity는 서로 다른 목적이므로 UI에 노출하거나 혼합하지 않는다.

## 3. Scope

### Included

- [x] presenter가 explicit repair 전이 `RecoveryRequired -> Projecting -> Verifying -> Completed`를 허용한다.
- [x] attachment controller가 projection repair start/run과 document asset readback을 조합한다.
- [x] document recovery row에 실제 callback이 있을 때만 복구 버튼을 렌더링하고 desktop entry에 연결한다.

### Excluded

- [x] failed source import의 동일 operation retry는 후속 task로 넘긴다.
- [x] drag/drop과 existing asset chooser는 변경하지 않는다.
- [x] 새 native repair repository나 state machine을 만들지 않는다.

## 4. Functional Units

### Functional Unit 1. Repair orchestration

- [x] 입력은 document-scoped asset snapshot, injected projection transport, current asset query다.
- [x] start 성공 후 원래 attachment row를 `Projecting`, run 성공 후 `Verifying`으로 전이한다.
- [x] repair `succeeded`와 document asset readback 성공이 모두 확인되어야 `Completed`가 된다.
- [x] retryable/fatal/bridge/readback 실패는 safe error와 `RecoveryRequired`를 유지한다.

### Functional Unit 2. Action visibility and identity safety

- [x] `canRepair=true` row와 실제 callback이 모두 있을 때만 repair button을 표시한다.
- [x] callback은 내부 attachment operation identity를 closure로 전달하되 DOM에 출력하지 않는다.
- [x] projection repair operation ID, version ID, path, raw error를 표시하지 않는다.
- [x] 중복 클릭 중에는 row가 Projecting으로 바뀌어 repair button이 사라진다.

## 5. Architecture Notes

- [x] controller는 application-owned `DesktopProjectionTransport`와 query port에만 의존한다.
- [x] native repair state machine과 projection runtime이 durable side effect와 freshness 검증을 소유한다.
- [x] React는 callback과 presentation capability만 소비한다.
- [x] filesystem/Tauri/environment 접근을 controller와 UI에 추가하지 않는다.
- [x] attachment operation identity와 projection repair identity를 명시적으로 분리한다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] repair attempt policy는 기존 native composition-root 기본값을 사용한다.
- [x] runtime 중 retry policy나 endpoint를 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 기존 projection repair usecase의 terminal event ownership을 유지하고 UI 클릭 로그를 추가하지 않는다.

### Field Debug Log

- [x] 기본 비활성을 유지하고 operation/file identity를 기록하지 않는다.

### Development Log

- [x] fake transport call sequence로 검증하며 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 허용 전이는 `RecoveryRequired -> Projecting -> Verifying -> Completed`다.
- [x] repair 실패는 `RecoveryRequired`로 되돌아가며 stable safe error를 가진다.
- [x] stale generation/operation update는 무시한다.
- [x] terminal completed replay는 기존 idempotency를 유지한다.
- [x] UI boolean 조합으로 repair 상태를 만들지 않는다.

## 9. TDD Plan

- [x] presenter repair 전이와 stale identity 실패 테스트를 먼저 작성한다.
- [x] controller start/run/readback 성공과 repair failure 테스트를 먼저 작성한다.
- [x] React callback 유무에 따른 버튼 visibility test를 먼저 작성한다.
- [x] projection transport와 asset query를 fake로 대체한다.
- [x] 최소 orchestration/UI wiring 후 관련 suite와 asset build를 실행한다.

## 10. Implementation Checklist

- [x] failing tests를 추가하고 RED를 확인한다.
- [x] presenter repair transition과 stale error clearing을 구현한다.
- [x] `repairDesktopAttachmentProjection` controller function을 구현한다.
- [x] panel callback과 recovery action을 추가한다.
- [x] desktop entry에서 injected projection/query clients를 연결한다.
- [x] focused tests와 desktop build를 실행한다.

## 11. Validation Checklist

- [x] successful repair는 start -> run -> readback 순서다.
- [x] repair success만으로 완료하지 않고 asset readback을 확인한다.
- [x] repair failure와 readback failure는 RecoveryRequired다.
- [x] 버튼은 실제 callback과 canRepair가 있을 때만 보인다.
- [x] duplicate repair action은 active state에서 차단된다.
- [x] operation/version/path/raw error가 visible UI에 없다.
- [x] 기존 import/cancel/preview/open/unlink가 회귀하지 않는다.

## 12. Completion Report

- [x] 구현한 repair 전이와 orchestration을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] readback/identity/privacy 검증 결과를 기록한다.
- [x] source retry와 drag/drop 후속 위험을 기록한다.

완료 결과:

- 기존 durable projection repair operation과 transport를 재사용해 `repairDesktopAttachmentProjection` orchestration을 추가했다. 새 native state machine이나 저장소는 만들지 않았다.
- presenter는 identity가 일치하는 명시적 `RecoveryRequired -> Projecting -> Verifying -> Completed` repair progression만 허용하며 repair 시작 시 이전 오류를 제거한다. stale generation/operation과 terminal mutation은 계속 무시한다.
- controller는 `startRepair -> runRepair -> document asset readback` 순서로 실행하고, repair가 `succeeded`이며 원래 asset ID 또는 safe filename이 authoritative list에서 확인된 경우에만 attachment row를 Completed로 전이한다.
- retryable/fatal repair 결과, bridge exception, readback mismatch는 row를 `RecoveryRequired`로 되돌리고 stable safe error를 유지한다.
- progress callback이 Projecting과 Verifying snapshot을 즉시 entry에 전달하므로 복구 중 버튼이 사라지고 중복 실행이 차단된다.
- document inspector는 `canRepair=true`와 실제 callback이 모두 있을 때만 Lucide 복구 icon button을 표시한다. attachment/projection operation ID는 closure 내부에서만 사용하고 DOM에는 출력하지 않는다.
- desktop entry는 existing projection/query clients를 주입하고 repair 완료 시 authoring history를 새로 읽는다.
- RED: presenter는 recovery에서 projecting으로의 전이를 거부했고, controller export와 UI repair action이 없었으며, 중간 progress가 전달되지 않았다.
- GREEN: 관련 presenter/controller/authoring/transport/visual 테스트 59개가 통과하고 desktop assets build가 통과했다. Rust `projection_repair_operation_runtime_tests` 3개와 transport contract 2개도 모두 통과했다.
- 남은 위험은 source import 실패의 same-operation retry가 없고, drag/drop과 existing-asset chooser가 document UI에 아직 연결되지 않았다는 점이다.

## 13. Next Task Decision Hook

- [x] Phase 1-2 남은 차이를 확인한다.
- [x] 다음 우선순위를 source retry, drag/drop, existing asset chooser 중 선택한다.
- [x] 다음 task를 기능 2~3개와 TDD/검증으로 제한해 생성하고 즉시 실행한다.
- [x] AGENTS.md와 macOS local-only scope를 확인한다.

## 14. Stop Conditions

- [ ] 기존 projection repair가 attachment projection을 안전하게 복구하지 못한다.
- [ ] authoritative readback으로 성공을 검증할 수 없다.
- [ ] 관련 tests/build를 실행할 수 없다.
- [ ] 사용자 결정이나 외부 권한이 필요하다.
