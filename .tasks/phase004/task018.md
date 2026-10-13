# Task 018. Search Duration Metrics Contract Wiring

## 1. Task Purpose

- [x] 전역 검색 결과 summary가 실제 검색 duration을 표시할 수 있도록 navigator model 계약과 desktop controller를 연결한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 `N개 결과 · NNms` 표시와 300ms 성능 기준의 사용자 확인 기반을 만든다.
- [x] 완료 후 검색 query 경로는 주입 가능한 clock으로 duration을 측정하고, React navigator는 모델 메트릭을 presenter에 전달한다.

## 2. Current Context

- [x] Task017에서 검색 결과 summary presenter와 선택적 UI option 표시가 완료되었다.
- [x] 현재 `DocumentNavigatorModel`에는 search duration을 보존하는 필드가 없다.
- [x] `desktop_navigator_controller.ts`는 full-text search 결과를 navigator result로 변환하면서 메트릭을 전달하지 않는다.
- [x] 이번 태스크는 실제 storage/search index 성능 개선이 아니라 측정값 전달 계약에 집중한다.

## 3. Scope

### Included

- [x] `DocumentNavigatorResult`와 `DocumentNavigatorModel`에 선택적 `searchMetrics.durationMs` 계약을 추가한다.
- [x] `loadDesktopDocumentNavigator` 검색 경로에 주입 가능한 clock을 추가하고 duration을 측정한다.
- [x] React navigator가 option 값이 없으면 model searchMetrics를 사용하도록 연결한다.

### Excluded

- [x] p95 집계 저장소나 성능 대시보드는 구현하지 않는다.
- [x] asset 검색 결과 duration과 그룹은 구현하지 않는다.
- [x] Tauri/Rust native search bridge의 schema 변경은 이번 태스크에서 요구하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: navigator result/model에 searchMetrics 계약을 추가한다.
- [x] 입력: `DocumentNavigatorResult.searchMetrics.durationMs`.
- [x] 출력: `DocumentNavigatorModel.searchMetrics.durationMs`.
- [x] 성공 조건: result 적용 후 model이 duration을 보존한다.
- [x] 실패 조건: view 전환, filter 변경, 실패, close에서는 낡은 metrics가 남지 않는다.

### Functional Unit 2

- [x] 구현할 기능: desktop navigator controller가 검색 호출 duration을 측정한다.
- [x] 입력: full-text filter와 주입된 clock.
- [x] 출력: 검색 결과 model의 `searchMetrics.durationMs`.
- [x] 성공 조건: fake clock으로 42ms가 측정되고 UI에 표시 가능하다.
- [x] 실패 조건: getDocumentNavigator 일반 조회에는 검색 duration을 만들지 않는다.

### Functional Unit 3

- [x] 구현할 기능: React navigator가 model metrics를 summary presenter에 연결한다.
- [x] 입력: `model.searchMetrics` 또는 명시적 `options.searchMetrics`.
- [x] 출력: `N개 결과 · NNms` 문구.
- [x] 성공 조건과 실패 조건: option이 있으면 명시적 option이 우선하고, 없으면 model 값이 사용된다.

## 5. Architecture Notes

- [x] 공통 UI model은 외부 I/O 없이 메트릭 값을 운반한다.
- [x] controller는 desktop adapter 계층에서 clock port를 주입받아 외부 시간 접근을 테스트 가능하게 만든다.
- [x] React view는 시간 측정이나 계산을 수행하지 않고 presenter에만 위임한다.
- [x] 도메인/유스케이스 규칙은 변경하지 않는다.
- [x] 외부 환경 값, 전역 설정, 파일시스템 접근은 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 변수를 읽지 않는다.
- [x] clock은 명시적 인자 또는 기본 adapter로 전달한다.
- [x] 런타임 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이번 태스크는 UI 표시 메트릭 전달만 다루므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] 검색 overlay lifecycle과 navigator state transition의 기존 상태를 변경하지 않는다.
- [x] metrics는 상태가 아니라 표시용 immutable metadata로 취급한다.

## 9. TDD Plan

- [x] UI model result 적용 테스트를 먼저 작성한다.
- [x] filter 변경 시 기존 metrics가 제거되는 테스트를 작성한다.
- [x] controller 검색 duration 측정 테스트를 작성한다.
- [x] React render가 model metrics를 표시하는 테스트를 작성한다.
- [x] 외부 의존성은 fake clock과 fake client로 대체한다.
- [x] 오류 케이스에서 metrics가 남지 않는지 확인한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그를 정책에 맞게 추가한다.
- [x] 상태 관리가 필요한 경우 명시적 상태 전이로 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] `DocumentNavigatorResult`와 `DocumentNavigatorModel`에 선택적 search metrics를 추가했다.
- [x] `loadDesktopDocumentNavigator` 검색 경로가 주입 clock으로 duration을 측정하도록 변경했다.
- [x] React navigator summary가 model metrics 또는 명시 option을 presenter에 전달하도록 변경했다.
- [x] 생성/수정 파일: `packages/client-core/src/index.ts`, `packages/ui/src/index.ts`, `apps/desktop/src/desktop_navigator_controller.ts`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/desktop_navigator_controller_tests.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`, `.tasks/task018.md`.
- [x] 실행 테스트: controller/UI model/render 관련 node tests.
- [x] 남은 위험 요소: 실제 p95 300ms 집계와 asset 검색 결과 그룹은 후속 태스크에 남아 있다.
- [x] 후속 태스크에서 검색 결과 footer/empty/failed 상태의 시각적 완성도와 asset group truthful empty state를 다룬다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 검색 duration 전달 계약은 완료되었다.
- [x] 남은 목표 중 우선순위가 높은 작업은 전역 검색 overlay의 footer/empty/failed 상태를 Penpot 20260721 기준으로 완성하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명은 `.tasks/task019.md`이다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
