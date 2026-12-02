# Task 019. Global Search Overlay Footer and Empty State

## 1. Task Purpose

- [x] Global Search overlay가 Ready와 Empty 상태에서 같은 결과 footer와 사용자 친화적 상태 문구를 제공하도록 완성한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 Global Search footer, empty state, 내부 정보 비노출 목표에 기여한다.
- [x] 완료 후 검색 결과가 없는 경우에도 사용자는 검색이 완료되었고 몇 ms가 걸렸는지 확인할 수 있다.

## 2. Current Context

- [x] Task017에서 결과 summary presenter가 추가되었다.
- [x] Task018에서 실제 search duration이 navigator model까지 전달된다.
- [x] 현재 EmptyResult는 단순 `조건에 맞는 문서가 없습니다` 문구만 보여주고 footer/overlay 구조가 Ready와 다르다.
- [x] 이번 태스크는 검색 결과 그룹이 아닌 overlay 상태 피드백의 일관성을 다룬다.

## 3. Scope

### Included

- [x] Ready 상태에 `global-search-footer`를 추가한다.
- [x] Empty 상태에 query-aware empty state와 같은 footer를 추가한다.
- [x] footer와 empty state가 내부 ID, path, file name, raw error를 노출하지 않는지 테스트한다.

### Excluded

- [x] asset 검색 결과 group은 구현하지 않는다.
- [x] 검색 index 성능 개선은 구현하지 않는다.
- [x] Failed 상태의 retry flow 재설계는 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Ready 결과 footer 렌더링.
- [x] 입력: `DocumentNavigatorModel.items.length`, `model.searchMetrics.durationMs`.
- [x] 출력: `global-search-footer`의 `N개 결과 · NNms`.
- [x] 성공 조건: 결과 그룹 summary와 footer가 같은 presenter 계약을 사용한다.
- [x] 실패 조건: footer에 내부 id/path/raw query payload를 표시하지 않는다.

### Functional Unit 2

- [x] 구현할 기능: Empty 상태 overlay body 렌더링.
- [x] 입력: `DocumentNavigatorModel.displayState = EmptyResult`, optional filter, optional searchMetrics.
- [x] 출력: `검색 결과가 없습니다`와 footer.
- [x] 성공 조건: 검색 완료 상태와 duration을 명확히 표시한다.
- [x] 실패 조건: 사용자가 설정/내부 정보를 알아야 하는 문구를 표시하지 않는다.

### Functional Unit 3

- [x] 필요한 경우에만 작성한다.
- [x] 구현할 기능: CSS class를 추가해 footer와 empty state가 Penpot 20260721의 bounded panel 안에 머문다.
- [x] 입력과 출력: runtime 데이터 없음, 스타일 계약.
- [x] 성공 조건과 실패 조건: footer가 overlay 내부에 있고 44px action target 규칙을 깨지 않는다.

## 5. Architecture Notes

- [x] React view는 footer 표시만 수행하고, 결과 문구는 presenter에 위임한다.
- [x] 새 도메인 규칙을 추가하지 않는다.
- [x] 외부 I/O, 환경 값, filesystem 접근을 추가하지 않는다.
- [x] Empty 상태는 navigator model 상태를 그대로 사용하고 별도 boolean flag를 만들지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] footer 표시 여부는 명시적 model state와 metrics로 결정한다.
- [x] 런타임 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 화면 표시 변경만 수행하므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] Empty는 기존 navigator/overlay 상태에서 파생한다.
- [x] 플래그 조합을 추가하지 않는다.

## 9. TDD Plan

- [x] Ready footer render test를 먼저 작성한다.
- [x] Empty footer render test를 먼저 작성한다.
- [x] 내부 ID/path/raw error 비노출 테스트를 유지한다.
- [x] CSS class contract test를 추가한다.
- [x] 외부 의존성은 없다.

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

- [x] Ready와 Empty 상태에 global search footer를 추가했다.
- [x] Empty 상태 문구를 global search overlay에 맞는 한국어 copy로 정리했다.
- [x] CSS class로 footer/empty state를 bounded overlay 안에 배치했다.
- [x] 생성/수정 파일: `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/public/styles.css`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`, `apps/desktop/tests/shared_shell_visual_contract_tests.ts`, `.tasks/task019.md`.
- [x] 실행 테스트: navigator render, shared shell visual contract, global search metadata presenter.
- [x] 남은 위험 요소: asset group과 failed retry detail은 후속 태스크에 남아 있다.
- [x] 후속 태스크: asset 검색 결과의 truthful placeholder 또는 실제 asset search model 연결 중 plan 우선순위에 따라 선택한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Global Search footer와 Empty 상태는 완료되었다.
- [x] 남은 목표 중 우선순위가 높은 작업은 asset 검색 결과 그룹을 거짓 없이 표현할 계약을 정하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명은 `.tasks/task020.md`이다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
