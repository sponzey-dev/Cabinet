# Task 009. 다중 첨부 작업 큐와 부분 성공

## 1. Task Purpose

- [x] document asset controller가 선택된 각 파일의 immutable operation snapshot을 생성·갱신하게 한다.
- [x] Phase 1의 per-file progress와 deterministic partial outcome 목표 및 `ATT-001`, `ATT-003`, `OPS-001`에 기여한다.
- [x] 완료 후 한 파일 실패가 다음 파일 처리를 막지 않고 같은 문서 재마운트에서 queue 상태가 보존되어야 한다.

## 2. Current Context

- [x] Task 008에서 wire status와 per-file presentation snapshot 계약을 추가했다.
- [x] 기존 import loop는 첫 오류에서 전체 작업을 `Failed`로 종료하고 하나의 operation ID만 보유한다.
- [x] current revision guard는 파일마다 새로 읽는 기존 안전 계약을 유지해야 한다.
- [x] UI queue 렌더링과 native post-commit emission은 이 task 범위 밖이다.

## 3. Scope

### Included

- [x] 선택된 파일별 operation snapshot queue를 controller snapshot에 추가한다.
- [x] 각 status poll을 해당 파일 snapshot에 적용하고 실패 후 다음 파일을 계속 처리한다.
- [x] aggregate Completed/Failed 결과와 same-document remount 보존, different-document reset을 정의한다.

### Excluded

- [x] React queue UI와 drag/drop은 후속 task로 넘긴다.
- [x] native repository schema와 worker stage emission은 변경하지 않는다.
- [x] 병렬 import는 도입하지 않고 기존 순차 처리와 current guard 갱신을 유지한다.

## 4. Functional Units

### Functional Unit 1. Queue 생성과 갱신

- [x] picker descriptor마다 operation ID를 한 번 생성하고 안전한 snapshot을 만든다.
- [x] progress callback은 aggregate snapshot과 전체 immutable queue를 전달한다.
- [x] status는 generation/operation identity가 일치하는 항목에만 적용한다.
- [x] 빈 operation ID는 해당 파일 failure로 기록하고 다음 파일을 처리한다.

### Functional Unit 2. 부분 성공

- [x] 첫 파일 실패·둘째 파일 성공 시 queue에 Failed와 Completed가 함께 남는다.
- [x] 성공 파일은 durable list readback으로 확인되어야 Completed로 최종 인정한다.
- [x] 하나 이상 실패하면 aggregate는 Failed이며 성공 association은 유지한다.
- [x] 모든 파일 성공 시 aggregate는 Completed다.

### Functional Unit 3. remount 보존

- [x] 같은 document load는 queue와 terminal outcome을 보존한다.
- [x] 다른 document load는 이전 queue와 error를 제거한다.
- [x] picker cancellation은 operation cancellation과 구분되어 queue를 만들지 않고 Idle로 돌아간다.
- [x] stale load generation은 queue를 덮지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop controller와 tests다.
- [x] controller는 transport port와 presentation reducer를 조합하고 filesystem/Tauri를 직접 호출하지 않는다.
- [x] current document와 asset readback은 기존 injected clients를 사용한다.
- [x] queue는 immutable DTO이며 React state나 native row를 직접 포함하지 않는다.
- [x] 순차 orchestration을 유지해 변경 폭과 revision conflict 위험을 제한한다.

## 6. Configuration Rules

- [x] 환경 변수/외부 설정을 추가하지 않는다.
- [x] polling 횟수와 간격의 기존 상수는 이 task에서 변경하지 않는다.
- [x] 후속 scheduler 주입 전까지 runtime 중 설정 재조회·변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] controller 로그를 추가하지 않는다. native/usecase event ownership을 유지한다.

### Field Debug Log

- [x] 비활성 상태를 유지하고 filename/path를 기록하지 않는다.

### Development Log

- [x] 테스트 callback snapshot으로 전이를 검증하며 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 각 queue item은 Task 008의 단일 stage를 사용한다.
- [x] aggregate 상태는 queue terminal 결과에서 결정하고 boolean 조합으로 별도 진실을 만들지 않는다.
- [x] picker cancel은 Idle, operation cancel은 item Cancelled로 구분한다.
- [x] terminal item은 late poll로 변경되지 않는다.

## 9. TDD Plan

- [x] queue 생성·partial success·remount 테스트를 먼저 작성하고 실패를 확인한다.
- [x] 최소 snapshot field와 orchestration 변경으로 통과시킨다.
- [x] existing single-file/current-guard/cancel/readback tests를 함께 실행한다.
- [x] transport는 fake client로 대체한다.
- [x] built desktop assets로 import type path를 검증한다.

## 10. Implementation Checklist

- [x] 실패 tests를 먼저 추가하고 RED를 기록한다.
- [x] controller snapshot에 readonly operations를 추가한다.
- [x] file별 operation ID와 snapshot을 생성한다.
- [x] poll 결과와 failure를 item reducer로 반영한다.
- [x] partial outcome 뒤 durable readback과 aggregate result를 결정한다.
- [x] same/different document load reset 규칙을 구현한다.
- [x] focused tests와 asset build를 실행한다.

## 11. Validation Checklist

- [x] 두 파일 중 하나 실패 시 나머지가 계속 실행된다.
- [x] 성공 item은 durable readback 뒤 Completed다.
- [x] failed item은 stable error만 보유한다.
- [x] queue에 handle/path/raw exception이 없다.
- [x] file마다 current version guard를 다시 읽는다.
- [x] same-document remount는 queue를 보존하고 document 변경은 제거한다.
- [x] picker cancel과 operation cancel이 구분된다.
- [x] 기존 tests가 회귀하지 않는다.

## 12. Completion Report

- [x] 변경과 aggregate 규칙을 요약한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] partial success와 remount evidence를 기록한다.
- [x] UI/native 후속 위험을 기록한다.
- [x] Task 010 우선순위를 기록한다.

완료 결과:

- `DesktopAssetControllerSnapshot.importOperations`에 파일별 immutable operation snapshot queue를 추가했다.
- 파일 하나가 실패해도 다음 파일의 import와 current revision guard 재조회가 계속되며, 성공 항목은 durable asset list readback 이후에만 `Completed`가 된다.
- 일부 실패 시 aggregate는 `Failed`, 전체 성공 시 `Completed`로 결정한다. 성공한 association은 일부 실패 때문에 롤백하지 않는다.
- 같은 문서를 다시 load하면 terminal queue를 보존하고, 다른 문서로 전환하면 이전 queue와 오류를 제거한다. operation cancel은 해당 item을 `Cancelled`로 전이한다.
- RED: 새 partial-success 테스트에서 첫 실패가 둘째 파일 실행을 중단했고, document 전환 시 queue가 초기화되지 않는 실패를 확인했다.
- GREEN: `node --test apps/desktop/tests/attachment_operation_presenter_tests.ts apps/desktop/tests/desktop_asset_controller_tests.ts apps/desktop/tests/tauri_asset_import_transport_tests.ts apps/desktop/tests/desktop_react_authoring_surfaces_tests.ts apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts` 결과 73개 통과, 0개 실패다.
- `node scripts/build_desktop_assets.mjs`가 통과했다.
- queue snapshot에는 opaque handle, 원본 경로, raw exception을 포함하지 않으며 표시명은 presenter에서 안전하게 정규화한다.
- 남은 위험은 native projection 후처리 실패가 현재 `completed` 상태로 응답될 수 있다는 점이다. UI queue를 연결하기 전에 Task 010에서 이 상태 계약을 `recovery_required`로 바로잡는다.

## 13. Next Task Decision Hook

- [x] Phase 1 목표 달성 여부를 확인한다.
- [x] 미달이면 native post-commit stage/journal 또는 UI queue 중 의존상 먼저 필요한 task를 생성한다.
- [x] 기능 2~3개와 TDD/검증으로 제한하고 즉시 실행한다.
- [x] AGENTS.md와 current product scope를 확인한다.

## 14. Stop Conditions

- [ ] 기존 API가 partial success를 표현할 수 없어 native 계약 변경이 반드시 선행되어야 한다.
- [ ] operation identity 재사용 정책이 불명확해 idempotency를 보장할 수 없다.
- [ ] 관련 tests를 실행할 수 없다.
- [ ] 사용자 결정 또는 외부 권한이 필요하다.
