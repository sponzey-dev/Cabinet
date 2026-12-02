# Task 028. 지식 지도 필터와 선택 inspector 일관성 보정

## 1. Task Purpose

- [x] 이 태스크의 목적은 Knowledge Map에서 검색 필터가 적용될 때 우측 inspector가 현재 보이는 노드만 기준으로 상세를 표시하도록 보정하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 6 `Knowledge Map / Explore in Context` 중 filter bar와 selected inspector 일관성 목표에 기여한다.
- [x] 완료 후 필터로 숨겨진 노드의 제목이나 상세가 inspector에 남지 않는다.

## 2. Current Context

- [x] Graph presenter는 내부 ID 대신 label과 kindLabel을 제공한다.
- [x] `filterTopologyVisualGraph`는 검색어 기준으로 visible nodes와 visible edges를 만든다.
- [x] `DesktopKnowledgeGraph`의 inspector 선택 계산은 필터 전 `presentedNodes`를 사용해, 숨겨진 selected node가 계속 표시될 수 있다.
- [x] 이 문제는 사용자가 메뉴/화면별 정보가 뒤섞인다고 느끼는 원인과 맞닿아 있다.

## 3. Scope

### Included

- [x] Graph visual search가 적용된 상태에서 inspector selected node를 visible nodes 기준으로 계산한다.
- [x] 숨겨진 selected node 상세가 visible text로 남지 않는 render test를 추가한다.
- [x] visible node가 남아 있지만 selected node가 숨겨졌을 때 선택 안내 문구를 표시한다.

### Excluded

- [x] Graph selection state 자체를 자동으로 다른 노드로 변경하지 않는다.
- [x] Graph query/native projection은 변경하지 않는다.
- [x] topology renderer, layout, camera persistence는 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: inspector selected node 계산을 `visibleNodes` 기준으로 변경한다.
- [x] 입력: `snapshot.selectedNodeId`, `visibleNodes`, `visibleEdges`.
- [x] 출력: selected inspector 또는 선택 안내 문구.
- [x] 성공 조건: selected node가 filter 밖에 있으면 inspector에 해당 title이 표시되지 않는다.
- [x] 실패 조건: filter 밖 노드의 title, breadcrumb, action button이 표시된다.

### Functional Unit 2

- [x] 구현할 기능: 필터 결과와 상세 패널의 사용자 문구를 일관되게 유지한다.
- [x] 입력: filtered graph with visible nodes.
- [x] 출력: `노드를 선택하면 연결 정보를 확인할 수 있습니다.` 안내.
- [x] 성공 조건: visible node가 존재하되 selected node가 hidden인 경우 empty result 메시지가 아니라 선택 안내가 표시된다.
- [x] 실패 조건: 없는 문서처럼 보이는 임시 상세나 내부 ID가 표시된다.

## 5. Architecture Notes

- [x] 변경 계층은 React presentation layer에 한정한다.
- [x] 도메인/유스케이스/인프라 계층은 변경하지 않는다.
- [x] 외부 I/O 접근은 없다.
- [x] Graph filtering은 기존 pure presenter/filter 결과를 사용한다.
- [x] UI component에서 새 도메인 규칙을 만들지 않고 visible projection 기준만 조정한다.

## 6. Configuration Rules

- [x] 새 외부 설정을 추가하지 않는다.
- [x] 필터/선택 동작을 runtime env로 바꾸지 않는다.
- [x] 설정 값 재조회나 동적 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] Graph selection state mutation이 아니라 visible projection 계산 보정이다.
- [x] hidden selected node를 boolean flag로 따로 관리하지 않는다.

## 9. TDD Plan

- [x] 숨겨진 selected node가 inspector에 표시되지 않는 실패 render test를 먼저 작성한다.
- [x] visible result가 남아 있으면 선택 안내 문구가 표시되는지 검증한다.
- [x] 내부 ID가 visible text에 나오지 않는 기존 검증을 유지한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `DesktopKnowledgeGraph` selected 계산을 `visibleNodes` 기준으로 변경한다.
- [x] incoming/outgoing count 계산이 selected visible node를 기준으로 유지되는지 확인한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 만들지 않았다.
- [x] 리팩터링과 기능 변경이 작은 UI 보정 단위로 제한되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Knowledge Map inspector가 필터 후 visible node만 기준으로 선택 상세를 표시하도록 보정했다.
- [x] 생성하거나 수정한 파일: `.tasks/task028.md`, `.tasks/task027.md`, `apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts`, `apps/desktop/src/react_exploration_surfaces.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts apps/desktop/tests/graph_display_presenter_tests.ts` 통과.
- [x] 검증한 항목: hidden selected node title 비노출, visible filter result 유지, 선택 안내 표시.
- [x] 남은 위험 요소: 실제 브라우저에서 graph canvas visual screenshot 비교는 후속 visual gate에서 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용: Phase 6의 graph toolbar/legend/visual evidence를 Penpot `20260721` 기준으로 더 좁혀야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 Graph visual fidelity, Canvas stable tooling, Attachments library, Backup guided safety, final visual gate다.
- [x] 다음 우선순위는 Phase 6 graph toolbar/legend/action consistency 또는 Phase 7 Canvas toolbar 안정성이다.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
