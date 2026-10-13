# Task 033. Desktop test baseline and attachment action contract repair

## 1. Task Purpose

- [x] Phase 015 기능 확장 전에 전체 desktop TypeScript 테스트 기준선을 녹색으로 복구한다.
- [x] 문서 attachment UI의 모든 사용자 action이 명시적 boundary, durability, readback, interaction test 계약을 갖게 한다.
- [x] 인자 기반 executable smoke가 일반 `node:test` 수집에서 제품 테스트처럼 실패하지 않도록 실행 경계를 분리한다.

## 2. Current Context

- [x] Task 032의 topology port와 dependency tests는 통과했다.
- [x] 전체 glob에서 새 attachment library/repair action 5개가 manifest에 없다는 실패를 확인했다.
- [x] `desktop_remote_product_smoke.ts`는 서버 URL을 요구하는 실행 파일이며 현재 macOS 개인 로컬 제품 범위 밖이다.
- [x] 실패를 무시한 채 renderer integration으로 넘어갈 수 없다.

## 3. Scope

### Included

- [x] attachment library close/retry/load-more/link와 import repair action 계약을 core manifest에 추가한다.
- [x] 각 action의 실제 boundary, durability, success readback, interaction test를 현재 controller/transport 흐름과 맞춘다.
- [x] remote executable smoke를 명시적 CLI 실행에서만 동작하게 하거나 일반 test collection과 분리한다.

### Excluded

- [x] remote workspace/server 기능을 구현하거나 활성화하지 않는다.
- [x] attachment 동작 또는 UI copy를 변경하지 않는다.
- [x] topology production adapter를 이 정리 태스크에 섞지 않는다.

## 4. Functional Units

### Functional Unit 1. Attachment action manifest completeness

- [x] 입력은 attachment panel의 literal `data-action` 집합이다.
- [x] 출력은 누락 0건인 immutable core action manifest다.
- [x] action ID 중복, callback 누락, boundary/durability 오분류를 실패로 처리한다.

### Functional Unit 2. Test/executable collection boundary

- [x] 일반 node test 실행은 외부 server URL 없이 로컬 테스트만 수집한다.
- [x] remote executable smoke는 명시적 인자를 받은 직접 실행에서만 remote behavior를 수행한다.
- [x] 이 변경으로 remote 제품을 현재 release gate에 포함하지 않는다.

## 5. Architecture Notes

- [x] presentation action manifest만 수정하고 domain/usecase/adapter 계약은 변경하지 않는다.
- [x] remote executable 경계는 outer adapter/test tooling에만 남긴다.
- [x] 환경 변수나 global setting을 추가하지 않는다.

## 6. Configuration Rules

- [x] runtime config를 추가하거나 재조회하지 않는다.
- [x] remote server URL은 명시적 executable argument로만 유지한다.

## 7. Logging Requirements

- [x] Product Log를 추가하지 않는다.
- [x] Field Debug Log를 추가하지 않는다.
- [x] Development output은 명시적 smoke 실행 결과로만 유지한다.

## 8. State Machine Requirements

- [x] 새 runtime 상태 전이는 없다.
- [x] 기존 attachment controller state를 manifest가 우회하지 않는다.

## 9. TDD Plan

- [x] manifest 누락과 test collection 실패를 전체 실행에서 먼저 확인했다.
- [x] core action manifest test를 계약 세부사항까지 강화한다.
- [x] 최소 manifest/runner 경계 수정 후 관련 테스트와 전체 desktop tests를 다시 실행한다.

## 10. Implementation Checklist

- [x] existing action contracts와 remote smoke entry를 읽는다.
- [x] 실패 계약 assertions를 먼저 추가한다.
- [x] 최소 manifest를 구현하고 이미 존재하는 canonical collection guard를 확인했다.
- [x] 관련 tests와 전체 desktop local test gate를 실행한다.
- [x] 기능 변경과 섞이지 않았는지 diff를 검토한다.

## 11. Validation Checklist

- [x] attachment action 누락이 0건이다.
- [x] action contract가 실제 native/view-state/route boundary와 일치한다.
- [x] 일반 tests가 server URL을 요구하지 않는다.
- [x] remote 제품이 현재 UI 또는 release gate에 노출되지 않는다.
- [x] 전체 desktop TypeScript tests가 통과한다.

## 12. Completion Report

- [x] `core_ui_action_manifest.ts`, attachment panel markup, action manifest test를 수정했다. 공식 local gate가 이미 remote executable을 제외하므로 runner 코드는 변경하지 않았다.
- [x] 관련 test 29건과 전체 desktop test 360건이 모두 통과했다.
- [x] 다음 범위는 Sigma/Graphology renderer adapter의 graph mapping, event/camera bridge, deterministic disposal이다.

## 13. Next Task Decision Hook

- [x] 기준선이 녹색이므로 Sigma/Graphology production adapter Task 034를 생성한다.
- [x] 실패가 남아 있지 않음을 확인했다.

## 14. Stop Conditions

- [ ] remote smoke가 현재 제품 기능에 실제로 연결되어 제거/분리할 수 없다.
- [ ] action boundary가 코드에서 확인되지 않아 제품 결정을 요구한다.
