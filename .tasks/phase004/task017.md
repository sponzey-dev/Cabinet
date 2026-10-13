# Task 017. Global Search Result Metadata Presenter

## 1. Task Purpose

- [x] 전역 검색 overlay의 결과 요약 문구를 UI 컴포넌트 내부 문자열 조립이 아니라 presenter 계약으로 분리한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 Global Search 목표 중 `N개 결과 · NNms` footer/summary 표시와 p95 300ms 성능 메타데이터 표시 기반에 기여한다.
- [x] 완료 후 문서 검색 결과 그룹은 결과 수와, 제공된 경우 검색 소요 시간을 사용자 친화적 한국어 문구로 표시한다.

## 2. Current Context

- [x] 현재 전역 검색 overlay는 `react_document_navigator.ts`에서 렌더링된다.
- [x] 이전 태스크에서 overlay lifecycle, Cmd+K/focus open, modal keyboard policy, 문서 결과 그룹 scaffold가 완료되었다.
- [x] 현재 `DocumentNavigatorModel`에는 검색 소요 시간 필드가 없고, `SearchAccessibleDocumentsView` 등 일부 검색 계약에만 `durationMs`가 존재한다.
- [x] 이번 태스크는 duration 값을 조작하지 않고, 값이 명시적으로 전달될 때만 표시하는 presenter 기반 계약을 먼저 만든다.

## 3. Scope

### Included

- [x] 검색 결과 수와 선택적 duration을 표시하는 pure presenter를 추가한다.
- [x] presenter 단위 테스트를 먼저 작성하고, 정상/무효 duration/복수 결과 문구를 검증한다.
- [x] 문서 결과 그룹 summary 렌더링이 presenter를 사용하도록 연결한다.

### Excluded

- [x] 검색 transport 또는 `DocumentNavigatorModel`에 실제 duration 필드를 추가하지 않는다.
- [x] 첨부 파일 검색 결과 그룹은 이번 태스크에서 구현하지 않는다.
- [x] 검색 성능 측정 수집과 p95 집계는 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: 검색 결과 summary presenter를 추가한다.
- [x] 입력: `documentCount`, 선택적 `assetCount`, 선택적 `durationMs`.
- [x] 출력: 사용자가 읽을 수 있는 한국어 summary 문자열.
- [x] 성공 조건: 결과 수가 합산되고 유효한 duration이 있으면 `N개 결과 · NNms`로 출력된다.
- [x] 실패 조건: 음수, 무한대, NaN duration은 표시하지 않는다.

### Functional Unit 2

- [x] 구현할 기능: React navigator 문서 결과 그룹 summary에 presenter를 연결한다.
- [x] 입력: `DocumentNavigatorModel.items.length`, 선택적 UI option의 검색 메트릭.
- [x] 출력: overlay 내 문서 결과 summary.
- [x] 성공 조건: 기존 `1개 결과` 표시가 유지되고, duration이 전달되면 `1개 결과 · 42ms`가 표시된다.
- [x] 실패 조건: 내부 ID, path, 원문 본문, 가짜 duration을 표시하지 않는다.

### Functional Unit 3

- [x] 필요한 경우에만 작성한다.
- [x] 구현할 기능: 후속 duration wiring을 위한 options 계약을 최소 확장한다.
- [x] 입력: `DesktopDocumentNavigatorOptions.searchMetrics`.
- [x] 출력: presenter에 명시적으로 전달되는 메트릭.
- [x] 성공 조건과 실패 조건: 메트릭이 없으면 기존 UI 동작이 유지된다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop adapter/presenter와 React view에 한정한다.
- [x] 도메인과 유스케이스는 변경하지 않는다.
- [x] presenter는 pure function으로 작성하고 외부 I/O, React, filesystem, network에 의존하지 않는다.
- [x] 외부 시스템 접근은 없다.
- [x] 후속 태스크에서 실제 duration을 transport/model로 전달할 때도 presenter 계약을 재사용한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값은 읽지 않는다.
- [x] 런타임 중간 설정 변경을 추가하지 않는다.
- [x] 검색 메트릭은 명시적 option 인자로만 전달한다.

## 7. Logging Requirements

### Product Log

- [x] 이번 태스크는 사용자 화면 summary 표시만 다루므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 현장 디버그 로그가 필요하지 않다.

### Development Log

- [x] 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] 기존 overlay lifecycle 상태머신을 변경하지 않는다.
- [x] summary presenter는 상태를 보유하지 않는다.

## 9. TDD Plan

- [x] 실패하는 presenter 단위 테스트를 먼저 작성한다.
- [x] 정상 케이스: document 결과 수만 표시한다.
- [x] 정상 케이스: document + asset 결과 수와 duration을 표시한다.
- [x] 실패/경계 케이스: 음수, NaN, 무한대 duration을 표시하지 않는다.
- [x] React render 테스트에서 duration option이 있을 때 summary 문구를 검증한다.
- [x] 외부 의존성은 없다.
- [x] 로그 정책 검증은 로그 미추가를 source/test로 확인한다.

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

- [x] 검색 결과 메타데이터 presenter와 테스트를 추가했다.
- [x] `react_document_navigator.ts`가 문서 결과 summary를 presenter로 생성하도록 변경했다.
- [x] 생성/수정 파일: `apps/desktop/src/global_search_result_metadata_presenter.ts`, `apps/desktop/tests/global_search_result_metadata_presenter_tests.ts`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`, `.tasks/task017.md`.
- [x] 실행 테스트: `node --test --experimental-strip-types apps/desktop/tests/global_search_result_metadata_presenter_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts`
- [x] 실행 테스트: 기존 global search/desktop UI 관련 broad node test suite.
- [x] 남은 위험 요소: 실제 검색 duration은 아직 `DocumentNavigatorModel`/transport에서 전달되지 않는다.
- [x] 후속 태스크: 검색 controller가 실제 query duration을 측정해 UI option/model에 전달하도록 계약을 확장한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 검색 overlay summary 표시 기반은 완료되었다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업은 실제 검색 duration 측정과 모델 전달이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명은 `.tasks/task018.md`이다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
