# Task 008. 첨부 파일별 진행 상태 표시 계약

## 1. Task Purpose

- [x] native attachment wire status를 boolean 조합 없이 파일별 immutable presentation snapshot으로 변환한다.
- [x] Phase 1의 “UI가 모든 native stage를 설명” 목표와 `ATT-003`, `UX-002`, `LOG-001`에 기여한다.
- [x] 완료 후 각 파일은 안전한 표시명, stage label, progress, cancel/retry/repair capability와 stable error만 노출한다.

## 2. Current Context

- [x] Task 007에서 authoritative attachment operation domain state machine을 추가했다.
- [x] desktop controller는 현재 하나의 `importState`와 하나의 `importOperationId`만 보유해 multi-file partial outcome을 설명하지 못한다.
- [x] wire status는 object import 단계와 legacy failure state를 제공하며 후속 native task에서 revision/projection/verification 상태가 추가될 예정이다.
- [x] 이 task는 mapper/view model만 추가하고 native durable schema와 UI component는 변경하지 않는다.

## 3. Scope

### Included

- [x] 모든 현재·계획 wire state를 exhaustive한 사용자 stage/status/capability로 매핑한다.
- [x] operation identity와 안전한 파일 표시명을 가진 immutable per-file snapshot reducer를 추가한다.
- [x] invalid wire state, unsafe filename, stale generation, terminal replay를 fail-closed test로 검증한다.

### Excluded

- [x] native worker가 새 post-commit state를 실제로 emit하는 변경은 후속 task로 넘긴다.
- [x] document attachment panel의 queue 렌더링은 후속 task로 넘긴다.
- [x] polling scheduler와 operation journal schema는 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Exhaustive stage mapper

- [x] 입력은 validated `DesktopAssetImportStatus.state`다.
- [x] 출력은 domain-equivalent stage, 한국어 label, terminal/retryable/recovery/cancellable capability다.
- [x] 현재 legacy state와 계획 state를 모두 명시적으로 처리해야 한다.
- [x] unknown string은 `ATTACHMENT_STATUS_UNSUPPORTED` typed error로 거부한다.

### Functional Unit 2. Per-file immutable snapshot

- [x] 입력은 opaque descriptor와 operation status이며 출력은 원본 path/handle을 제외한 snapshot이다.
- [x] operation ID는 내부 correlation용으로 유지하되 사용자 label에는 포함하지 않는다.
- [x] 파일 표시명은 basename만 허용하고 control/path segment를 제거하거나 안전한 fallback을 사용한다.
- [x] progress update는 동일 generation/operation에만 적용하고 terminal replay는 동일 객체를 반환한다.

### Functional Unit 3. Capability and failure presentation

- [x] pre-commit active stage만 cancel 가능하게 표시한다.
- [x] Conflict는 retry, RecoveryRequired는 repair, permanent failure는 explicit new attempt capability를 표시한다.
- [x] error presentation은 stable code만 보유하고 raw exception/path/body를 저장하지 않는다.
- [x] terminal·recovery capability 조합이 모순되면 test가 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation/controller boundary와 tests다.
- [x] domain 규칙을 다시 구현하지 않고 domain state 이름과 동일한 presentation stage를 사용한다.
- [x] Tauri invoke/raw response 검증은 transport에 남기고 mapper는 validated value만 받는다.
- [x] filesystem/path API를 사용하지 않고 문자열 경계 sanitization만 수행한다.
- [x] 외부 I/O와 전역 상태를 추가하지 않는다.

## 6. Configuration Rules

- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] 표시명 최대 길이는 명시적 함수 인자 기본값으로 고정하고 runtime 중 변경하지 않는다.
- [x] scheduler/timeout은 이 순수 mapper의 숨겨진 설정이 아니다.

## 7. Logging Requirements

### Product Log

- [x] mapper는 로그를 쓰지 않는다. 후속 usecase가 domain transition event를 소유한다.

### Field Debug Log

- [x] mapper는 로그를 쓰지 않으며 filename/operation ID를 debug payload로 만들지 않는다.

### Development Log

- [x] 테스트 assertion만 사용하며 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] per-file snapshot은 하나의 명시적 stage를 가진다.
- [x] `isImporting && failed` 같은 모순 boolean을 추가하지 않는다.
- [x] stale generation/operation update는 snapshot을 변경하지 않는다.
- [x] terminal replay와 invalid transition을 테스트 가능하게 유지한다.

## 9. TDD Plan

- [x] mapper/snapshot module이 없는 상태에서 실패 테스트를 먼저 작성한다.
- [x] 모든 wire state table, unsafe display name, stale update, capability test를 추가한다.
- [x] 최소 implementation으로 focused tests를 통과시킨다.
- [x] transport/controller 기존 tests를 함께 실행한다.
- [x] external dependency는 사용하지 않는다.

## 10. Implementation Checklist

- [x] 실패 테스트를 먼저 작성하고 RED를 기록한다.
- [x] presentation type, mapper, typed error를 추가한다.
- [x] snapshot create/update reducer를 추가한다.
- [x] safe display-name sanitization을 추가한다.
- [x] transport union에 계획 wire state를 명시적으로 추가한다.
- [x] focused 및 관련 desktop tests를 실행한다.

## 11. Validation Checklist

- [x] 모든 wire state가 누락 없이 매핑된다.
- [x] unknown state가 fallback success로 처리되지 않는다.
- [x] snapshot에 handle/path/body가 없다.
- [x] 사용자 label에 operation/internal ID가 없다.
- [x] cancel/retry/repair capability가 state contract와 일치한다.
- [x] stale update와 terminal replay가 쓰기를 유발하지 않는다.
- [x] 외부 framework/I/O/config 의존성이 없다.
- [x] 기존 transport/controller tests가 통과한다.

## 12. Completion Report

- [x] 변경 파일과 mapping 표를 요약한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 기존 회귀 test 결과를 기록한다.
- [x] native emission과 UI queue가 아직 남은 위험임을 기록한다.
- [x] Task 009 우선순위를 기록한다.

### 완료 결과

- `attachment_operation_presenter.ts`에 모든 current/planned wire state의 exhaustive mapper와 typed unsupported-state error를 추가했다.
- per-file immutable snapshot은 generation, internal operation ID, 안전한 basename, byte size, progress, 단일 stage와 capability를 보유하며 opaque handle/path/body를 보유하지 않는다.
- stale generation, operation mismatch, stage regression, terminal mutation은 기존 snapshot identity를 그대로 반환한다.
- transport status union/validator는 `preparing_revision`, `associating`, `projecting`, `verifying`, `conflict`, `recovery_required`, `failed`를 명시적으로 수용하고 unknown state는 거부한다.
- RED: presenter module 부재로 `ERR_MODULE_NOT_FOUND`가 발생했다.
- GREEN: presenter, transport, asset controller 관련 tests 32 passed, 0 failed다.
- `node scripts/build_desktop_assets.mjs`가 성공했다.
- 남은 위험: native는 새 post-commit 상태를 아직 emit하지 않으며 controller/UI는 파일별 snapshot 배열을 아직 소비하지 않는다.
- 다음 우선순위는 multi-file controller queue, partial outcome, same-document remount preservation이다.

## 13. Next Task Decision Hook

- [x] Phase 1 목표 달성 여부를 확인한다.
- [x] 미달이면 controller가 multi-file snapshots를 생성·갱신하는 task 또는 native post-commit emission task 중 선행 작업을 선택한다.
- [x] 다음 task를 기능 2~3개로 제한하고 즉시 실행한다.
- [x] AGENTS.md와 deferred scope를 확인한다.

## 14. Stop Conditions

- [x] wire status 의미가 native 구현과 모순되어 안전한 mapping을 결정할 수 없다.
- [x] durable schema migration이 선행되어야 하지만 호환 정책이 없다.
- [x] 관련 TypeScript tests를 실행할 수 없다.
- [x] 외부 권한이나 사용자 결정이 필요하다.
