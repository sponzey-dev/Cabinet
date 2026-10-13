# Task 026. 글로벌 검색 첨부 결과 열기 연결

## 1. Task Purpose

- [x] 이 태스크의 목적은 글로벌 검색 결과에 표시된 첨부 파일 행을 클릭했을 때 Assets 화면으로 이동하고 해당 첨부 파일이 선택되도록 연결하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 result opening과 return context 계약에 기여한다.
- [x] 완료 후 글로벌 검색은 문서 결과뿐 아니라 첨부 파일 결과도 실제 사용자 확인 가능한 화면으로 연결된다.

## 2. Current Context

- [x] Task025에서 native asset search runtime과 TS transport/model/controller 연결이 완료되어 검색 결과에 첨부 파일 목록을 전달할 수 있다.
- [x] `react_document_navigator.ts`는 `onOpenAsset` 콜백을 받으면 `open-search-asset` 행을 활성화한다.
- [x] `desktop_entry.ts`의 Navigator surface는 아직 `onOpenAsset`을 전달하지 않아 검색 결과 첨부 클릭이 비활성화될 수 있다.
- [x] `desktop_route_controller.ts`는 이미 `{ kind: "Assets", assetId }` route와 selection 검증을 지원한다.

## 3. Scope

### Included

- [x] Navigator surface에서 글로벌 검색 첨부 결과 클릭 콜백을 전달한다.
- [x] 첨부 결과 클릭 시 global search overlay를 `ResultOpened` 이벤트로 닫는다.
- [x] 첨부 결과 클릭 시 Assets route에 `assetId` selection을 명시적으로 전달한다.

### Excluded

- [x] Assets 화면의 파일 import, preview, unlink 기능은 변경하지 않는다.
- [x] 검색 결과에 raw file path, 내부 저장 경로, Git 용어를 표시하지 않는다.
- [x] 첨부 검색 성능 측정 게이트는 후속 Phase 11 검증 범위로 둔다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: 글로벌 검색 첨부 결과 클릭을 Assets route navigation으로 연결한다.
- [x] 입력: `assetId: string`.
- [x] 출력: `requestDesktopRoute({ kind: "Assets", assetId }, { workspaceId, assetId, originRoute })` 호출.
- [x] 성공 조건: Assets route가 선택된 asset identity를 route/selection에 모두 보유한다.
- [x] 실패 조건: route transition이 dirty document blocker 등으로 안정 상태가 되지 않으면 overlay 상태를 닫지 않는다.

### Functional Unit 2

- [x] 구현할 기능: 검색 overlay 상태머신에 Asset result opened 이벤트를 적용한다.
- [x] 입력: `GlobalSearchOverlayLifecycle` current state와 `{ kind: "Asset", assetId }` result event.
- [x] 출력: overlay closed state.
- [x] 성공 조건: 문서 결과와 같은 `ResultOpened` 상태 전이 계약을 사용한다.
- [x] 실패 조건: 별도 boolean flag 또는 숨겨진 overlay 상태를 만들지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React composition/controller wiring에 한정한다.
- [x] 도메인, 유스케이스, 인프라 계층은 변경하지 않는다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] route transition은 `desktop_route_controller` 계약을 통해 수행한다.
- [x] overlay 변경은 `global_search_overlay_lifecycle` 상태머신을 통해 수행한다.
- [x] 내부 asset id는 route selection과 data attribute에서만 사용하고 visible text로 표시하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정 파일이나 환경 값을 추가하지 않는다.
- [x] workspace id는 기존 bootstrap-local 상수 흐름을 유지한다.
- [x] 런타임 중간 환경 설정 삽입, 재조회, 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다. UI-only route transition이며 기존 로그 정책상 운영 로그 대상이 아니다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다. 현장 디버그 활성화 조건이 필요한 새 로그가 아니다.

### Development Log

- [x] Development Log는 추가하지 않는다. 테스트가 동작 증거를 제공한다.

## 8. State Machine Requirements

- [x] 상태머신이 필요하다. 기존 `global_search_overlay_lifecycle`을 사용한다.
- [x] 새 boolean flag를 만들지 않는다.
- [x] `ResultOpened` 이벤트의 `Asset` target을 사용한다.
- [x] route transition 성공 뒤 overlay closed state를 commit한다.
- [x] route transition 실패 시 overlay 상태를 보존한다.

## 9. TDD Plan

- [x] 실패하는 계약 테스트를 먼저 작성한다.
- [x] `desktop_entry.ts`가 `openSearchAsset` callback을 정의하는지 검증한다.
- [x] `openSearchAsset`이 `transitionGlobalSearchOverlay(... ResultOpened ... kind: "Asset")`을 사용하는지 검증한다.
- [x] `openSearchAsset`이 `requestDesktopRoute({ kind: "Assets", assetId }, ...)`를 호출하는지 검증한다.
- [x] Navigator surface에 `onOpenAsset: openSearchAsset`이 전달되는지 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 리팩터링 후 관련 테스트를 재실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트 조건을 정의한다.
- [x] `desktop_entry.ts`에 `openSearchAsset` callback을 추가한다.
- [x] Navigator surface callback map에 `onOpenAsset: openSearchAsset`을 추가한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준과 충돌하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름은 기존 명시적 overlay 상태머신으로 표현되었다.
- [x] 리팩터링과 기능 변경이 작은 변경 범위 안에서 구분되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: 글로벌 검색 첨부 결과 클릭을 Assets route의 selected asset 흐름으로 연결했다.
- [x] 생성하거나 수정한 파일: `.tasks/task026.md`, `.tasks/task025.md`, `apps/desktop/tests/desktop_entry_route_integration_tests.ts`, `apps/desktop/src/desktop_entry.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts` 통과.
- [x] 검증한 항목: overlay 상태머신 사용, Assets route selection 전달, navigator callback wiring, internal visible exposure 없음.
- [x] 남은 위험 요소: 실제 asset result를 클릭했을 때 native detail load까지 통합 UI에서 확인하는 browser/e2e 검증은 후속 task에서 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용: 검색 overlay의 action inventory와 keyboard/focus contract를 정리해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표: Phase 5 global search의 action inventory, keyboard/focus, route별 no Search sidebar residue 검증이 남았다.
- [x] 다음 우선순위: global search action inventory와 Search sidebar 제거 잔재 정리.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task027.md`로 결정한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
