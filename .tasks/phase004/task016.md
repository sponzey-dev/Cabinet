# Task 016. Global Search 문서 결과 Group Scaffold

## 1. Task Purpose

- [x] global search overlay 결과 영역을 Penpot 계획의 group 구조에 맞춰 현재 존재하는 문서 결과 group으로 명시한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 결과 group을 `문서`, `첨부 파일`로 구분해야 한다는 목표의 첫 단계다.
- [x] 완료 후 문서 검색 결과는 `문서` group heading, 결과 수 summary, 안정적인 group data attribute를 가진다.

## 2. Current Context

- [x] 현재 `DocumentNavigatorModel`은 문서 결과만 제공한다.
- [x] 첨부 파일 검색 결과 DTO와 UI presenter는 아직 global search overlay에 연결되어 있지 않다.
- [x] 기존 navigator results는 전체 결과 수를 h2로 직접 표시해 후속 asset group 확장을 위한 구조가 부족했다.
- [x] 이번 태스크는 asset 결과를 거짓으로 표시하지 않고 문서 group scaffold만 추가한다.

## 3. Scope

### Included

- [x] Navigator render test에 문서 result group 계약을 추가한다.
- [x] `react_document_navigator.ts`에서 문서 결과를 `search-result-group` section으로 감싼다.
- [x] group heading과 result count summary를 사용자-facing 한국어로 표시한다.

### Excluded

- [x] 첨부 파일 검색 결과 모델과 rendering은 후속 태스크로 넘긴다.
- [x] 검색 duration `NNms` 표시는 현재 model에 duration이 없으므로 후속 query metadata task로 넘긴다.
- [x] 검색 usecase, transport, index schema 변경은 이번 태스크에서 다루지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 문서 결과 group markup을 추가한다.
- [x] 입력은 `DocumentNavigatorModel.items`다.
- [x] 출력은 `data-search-result-group="document"`가 있는 section이다.
- [x] 실패 조건은 문서 group이 내부 id, path, `.md` 파일명을 visible text로 노출하는 경우다.

### Functional Unit 2

- [x] 결과 수 summary를 group 내부에 표시한다.
- [x] 입력은 현재 문서 결과 수다.
- [x] 출력은 `N개 결과` 문구다.
- [x] 실패 조건은 후속 asset group이 없는데 asset 결과가 있는 것처럼 표시하는 경우다.

## 5. Architecture Notes

- [x] 변경 계층은 React presenter/component rendering 범위다.
- [x] `DocumentNavigatorModel` 계약을 변경하지 않는다.
- [x] asset result DTO가 생기기 전까지 UI가 asset result를 만들어내지 않는다.
- [x] 도메인, 유스케이스, transport, filesystem, 환경 값 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] 결과 수는 model input에서 명시적으로 계산한다.
- [x] 검색 duration threshold는 이번 태스크에서 도입하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요 없다.
- [x] overlay lifecycle은 기존 Task 012 상태머신을 유지한다.
- [x] 결과 group rendering은 current model state의 pure projection으로 유지한다.

## 9. TDD Plan

- [x] Navigator render test에 group class, document group id, heading, result count, asset group 미표시 검증을 먼저 추가한다.
- [x] 실패 테스트를 확인한다.
- [x] 최소 rendering 구현을 추가한다.
- [x] Navigator render tests를 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] `react_document_navigator.ts`의 ready results를 group section으로 감싼다.
- [x] `문서` heading에 stable id를 부여해 `aria-labelledby`로 연결한다.
- [x] `N개 결과` summary를 추가한다.
- [x] asset group을 아직 표시하지 않는다.
- [x] 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책을 위반하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 새 상태 flag를 추가하지 않았다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: global search navigator results에 `문서` group section과 result count summary를 추가했다.
- [x] 생성하거나 수정한 파일: `.tasks/task015.md`, `.tasks/task016.md`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_navigator_render_tests.ts` 통과.
- [x] 검증한 항목: 문서 group heading, result count, document group data attribute, asset group 미표시.
- [x] 남은 위험 요소: 첨부 파일 결과 group과 duration metadata는 아직 모델/transport 계약이 없다.
- [x] 후속 태스크에서 이어받아야 할 내용: global search result model을 문서와 첨부 파일 mixed result presenter로 확장한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task017.md`로 결정한다.
- [ ] 다음 태스크를 `task017.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
