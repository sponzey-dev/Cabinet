# Task 011. 문서 첨부 파일별 작업 상태 UI

## 1. Task Purpose

- [x] controller의 파일별 immutable attachment operation queue를 문서 inspector에 표시한다.
- [x] `.tasks/plan.md` Phase 2와 `ATT-001`, `ATT-003`의 truthful partial outcome 목표에 기여한다.
- [x] 완료 후 한 파일 성공과 다른 파일 실패·복구 필요 상태가 동시에 보이고 내부 식별자는 노출되지 않아야 한다.

## 2. Current Context

- [x] Task 009에서 per-file queue를, Task 010에서 native recovery state와 stable error 전달을 구현했다.
- [x] 현재 document attachment panel은 aggregate `Importing`, `Completed`, `Failed` 문구만 렌더링한다.
- [x] partial success일 때 현재 문구는 모든 파일이 실패한 것처럼 보이며 completed item도 보이지 않는다.
- [x] native repair/retry command는 아직 없으므로 이 task에서 허위 action을 제공하지 않는다.

## 3. Scope

### Included

- [x] 파일별 안전한 표시명, 단계 라벨, 진행률, terminal/recovery 상태를 list로 렌더링한다.
- [x] partial success aggregate 문구를 전체 실패와 구분하고 completed row를 유지한다.
- [x] 현재 취소 가능한 operation에만 cancel action을 연결하고 접근성 live status를 제공한다.

### Excluded

- [x] repair/retry native command와 operation replay는 후속 task로 넘긴다.
- [x] drag/drop과 existing asset chooser는 후속 Phase 2 task로 넘긴다.
- [x] Assets 전용 route의 레이아웃은 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Per-file operation list

- [x] 입력은 `snapshot.importOperations`의 safe presentation DTO다.
- [x] 출력은 파일 표시명, Korean userLabel, bounded progress와 상태 semantic이다.
- [x] operation ID, asset ID, path, handle, error code 원문은 visible UI와 data attribute에 출력하지 않는다.
- [x] completed, failed, conflict, recovery-required row를 서로 구분한다.

### Functional Unit 2. Aggregate and action truth

- [x] 일부 completed row가 있으면 aggregate failure 문구를 "일부 파일" 결과로 표현한다.
- [x] 전부 failed이면 전체 실패 문구를 유지한다.
- [x] 현재 `importOperationId`와 일치하고 `canCancel=true`인 row에만 취소 버튼을 노출한다.
- [x] repair/retry callback이 없는 상태에 동작하지 않는 버튼을 렌더링하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 React presentation, CSS, render tests다.
- [x] UI는 native wire state를 해석하지 않고 presenter가 만든 `AttachmentFileSnapshot`만 소비한다.
- [x] filesystem, Tauri invoke, environment 접근을 추가하지 않는다.
- [x] operation state 결정은 controller/presenter에 남기고 React에 도메인 규칙을 복제하지 않는다.
- [x] 내부 identity는 callback closure에만 사용하고 DOM attribute/text에는 넣지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] 표시 정책은 정적 presentation contract이며 runtime 중 변경하지 않는다.
- [x] viewport 대응은 기존 CSS breakpoint와 bounded inspector geometry를 사용한다.

## 7. Logging Requirements

### Product Log

- [x] UI render와 button click 로그를 추가하지 않는다.

### Field Debug Log

- [x] 기본 비활성을 유지하고 filename, operation identity를 기록하지 않는다.

### Development Log

- [x] SSR assertions로 렌더 결과를 검증하며 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] UI는 각 item의 단일 `stage`와 capability를 사용한다.
- [x] aggregate 문구는 queue terminal 결과에서 파생하고 별도 boolean 진실을 만들지 않는다.
- [x] component mount/unmount가 operation state를 변경하지 않는다.
- [x] repair/retry state transition은 후속 native/usecase task가 소유한다.

## 9. TDD Plan

- [x] completed/recovery/failed 혼합 queue SSR 테스트를 먼저 작성한다.
- [x] 내부 ID, path, stable error code가 visible markup에 없는지 테스트한다.
- [x] active cancellable row와 non-cancellable recovery row action 차이를 테스트한다.
- [x] 최소 React renderer와 CSS로 통과시킨다.
- [x] authoring workbench, visual contract, desktop asset tests를 회귀 실행한다.

## 10. Implementation Checklist

- [x] failing render tests를 추가하고 RED를 확인한다.
- [x] operation list renderer를 document attachment panel에 추가한다.
- [x] partial/all-failed aggregate message를 분리한다.
- [x] per-row semantic class, progress, live status, cancel action을 구현한다.
- [x] bounded responsive CSS를 추가한다.
- [x] focused tests와 desktop asset build를 실행한다.

## 11. Validation Checklist

- [x] completed row가 다른 item 실패 후에도 보인다.
- [x] recovery row가 실패와 다른 Korean label로 표시된다.
- [x] partial failure가 전체 실패로 표현되지 않는다.
- [x] 취소 가능한 현재 row만 cancel action을 가진다.
- [x] repair callback이 없는 row에 허위 repair button이 없다.
- [x] operation ID, asset ID, path, handle, raw error code가 visible markup에 없다.
- [x] inspector layout이 bounded하고 긴 이름이 overflow를 만들지 않는다.
- [x] 기존 preview/open/unlink actions가 회귀하지 않는다.

## 12. Completion Report

- [x] 변경한 per-file UI contract를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] privacy/accessibility/geometry 검증을 기록한다.
- [x] repair/retry와 drag/drop 후속 위험을 기록한다.

완료 결과:

- document attachment inspector가 `snapshot.importOperations`를 safe presentation DTO로 렌더링하며 파일 표시명, Korean stage label, bounded progress, terminal/recovery semantic을 파일별로 유지한다.
- completed, failed, conflict, recovery-required row에 서로 다른 semantic stage와 시각 경계를 적용했다. 한 파일 실패가 이미 완료된 row를 숨기지 않는다.
- 일부 성공이 존재하는 aggregate failure는 "일부 파일은 첨부되었고 나머지는 확인이 필요합니다"로 표시해 전체 실패와 구분한다.
- 취소 버튼은 `snapshot.importOperationId`와 일치하며 `canCancel=true`인 현재 row 하나에만 렌더링한다. repair command가 없는 recovery row에는 동작하지 않는 버튼을 만들지 않았다.
- operation ID는 React key/callback identity로만 사용하며 DOM text/data attribute에 쓰지 않는다. safe display DTO의 path 제거와 함께 stable error code, handle, asset ID도 operation UI에 노출하지 않는다.
- operation list는 `aria-live=polite`, 단계별 safe data attribute, icon, progress label을 가지며, 184px bounded scroll과 ellipsis 규칙으로 inspector geometry를 보호한다.
- RED: 기존 UI에서 partial 문구, operation rows, stage attributes, active-row cancel 구분이 모두 없어 SSR 테스트 2개가 실패했다.
- GREEN: authoring workbench와 shared visual contract를 포함한 관련 UI/controller/presenter 테스트 52개가 모두 통과했고 `node scripts/build_desktop_assets.mjs`도 통과했다.
- 남은 위험은 recovery/retry가 아직 실제 native command와 연결되지 않았고 drag/drop과 existing-asset chooser가 document inspector에 없다는 점이다.

## 13. Next Task Decision Hook

- [x] Phase 2 completion 차이를 확인한다.
- [x] 다음 우선순위를 durable repair action, drag/drop, existing asset link UI 중 실제 의존성으로 선택한다.
- [x] 다음 task를 기능 2~3개와 TDD/검증으로 제한해 생성하고 즉시 실행한다.
- [x] AGENTS.md와 macOS local-only scope를 확인한다.

## 14. Stop Conditions

- [ ] safe presentation DTO가 필요한 UI 상태를 표현하지 못한다.
- [ ] 현재 operation과 취소 대상 identity를 안전하게 구분할 수 없다.
- [ ] React render tests 또는 asset build를 실행할 수 없다.
- [ ] 사용자 결정이나 외부 권한이 필요하다.
