# Task 082. 대규모 문서 이력 가상 창과 키보드 초점

## 1. Task Purpose

- [x] 누적 문서 이력이 100개를 넘더라도 인스펙터 DOM과 렌더 비용을 제한한다.
- [x] `.tasks/plan.md` Phase 5의 history virtualization, focus 유지, 200개 fixture 검증을 완료한다.
- [x] 완료 후 사용자는 내부 version ID를 보지 않고 50개 단위의 이력 창을 이전/다음으로 탐색하며 비교 선택을 유지할 수 있어야 한다.

## 2. Current Context

- [x] Task 067에서 50개 cursor pagination, 누적/중복 제거, load-more 실패 재시도를 구현했다.
- [x] Task 079에서 diff hunk는 50개 고정 window로 제한했지만 문서 이력은 누적 항목 전체를 DOM에 렌더링한다.
- [x] 이력 비교 선택 상태는 version identity를 내부 callback에만 사용하고 사용자 화면에는 revision label을 표시한다.
- [x] 현재 릴리스 대상은 macOS 개인용 로컬 앱이며 서버, SaaS, 타 OS 제품 구현은 제외한다.

## 3. Scope

### Included

- [x] framework-free history window model과 경계 전이를 구현한다.
- [x] 100개 초과 이력을 50개 이하 DOM 항목으로 렌더링하고 사용자용 범위/전체 개수와 이전/다음 action을 표시한다.
- [x] 창 전환 뒤 keyboard focus를 새 창의 안정적인 사용자 action으로 이동하고 기존 두-version 비교 선택을 보존한다.

### Excluded

- [x] history backend cursor/page size와 version store schema를 변경하지 않는다.
- [x] 이력 검색, 날짜 필터, 무한 스크롤을 추가하지 않는다.
- [x] background diff operation과 restore 대형 diff 해제는 후속 태스크로 남긴다.

## 4. Functional Units

### Functional Unit 1

- [x] `create/next/previous/reconcileDocumentHistoryWindow(totalCount)` 순수 전이를 정의한다.
- [x] 100개 이하에서는 전체를 한 창으로 유지하고, 101개 이상에서는 창 크기를 50으로 제한한다.
- [x] 항목 추가/제거 시 start index를 유효 범위로 보정하고 항목 순서를 바꾸지 않는다.

### Functional Unit 2

- [x] history panel이 window slice만 `li`로 렌더링한다.
- [x] 사용자에게 `1-50 / 200` 형식의 한국어 범위 상태와 이전/다음 이력 action을 제공한다.
- [x] 비교 선택, current compare, restore preview callback에는 원래 entry identity를 그대로 전달하되 visible/aria text에는 identity를 넣지 않는다.

### Functional Unit 3

- [x] 창 전환 버튼을 keyboard로 실행한 뒤 새 창의 첫 이력 action에 focus를 이동한다.
- [x] 두-version 비교 선택이 서로 다른 창에 있어도 selection state와 compare action 활성 상태를 유지한다.
- [x] 새 history query 또는 문서 전환으로 entry identity 집합이 바뀌면 첫 창으로 초기화한다.

## 5. Architecture Notes

- [x] window 계산은 framework-free presentation model에 두고 React는 결과를 렌더링한다.
- [x] Domain/usecase/transport/cursor 계약은 변경하지 않는다.
- [x] UI는 version ID를 계산하거나 해석하지 않고 opaque callback identity로만 전달한다.
- [x] 파일시스템, 네트워크, 환경 변수 접근을 추가하지 않는다.
- [x] React effect는 focus side effect만 담당하고 window 결정 규칙을 포함하지 않는다.

## 6. Configuration Rules

- [x] window threshold 100과 size 50은 코드 내 불변 presentation policy로 둔다.
- [x] 외부 설정 파일, 환경 변수, local storage preference를 추가하지 않는다.
- [x] 런타임 중 window 정책을 재설정하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 로컬 이력 창 이동과 focus 이동은 운영 사건이 아니므로 Product Log를 추가하지 않는다.
- [x] version identity, 제목, summary를 로그에 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug 경로를 만들지 않는다.
- [x] 향후 진단에서도 count bucket과 window index 외 원문은 허용하지 않는다.

### Development Log

- [x] window 검증은 assertion으로 수행하고 production Development Log를 추가하지 않는다.
- [x] 임시 DOM dump와 version identity 출력을 추가하지 않는다.

## 8. State Machine Requirements

- [x] window 상태를 `totalCount, startIndex, endExclusive, windowSize, virtualized` 값으로 명시한다.
- [x] 이벤트를 `NextRequested, PreviousRequested, EntriesReconciled`에 대응하는 순수 함수로 표현한다.
- [x] 첫/마지막 창 경계는 동일 상태를 반환하고 out-of-range index를 만들지 않는다.
- [x] focus 요청은 `None` 또는 `FocusFirstVisible` 명시 상태로 표현하고 boolean 조합을 사용하지 않는다.

## 9. TDD Plan

- [x] 0, 100, 101, 200, 201개 경계에서 실패하는 순수 model test를 먼저 작성한다.
- [x] next/previous/reconcile의 경계와 결정성 테스트를 작성한다.
- [x] 200개 fixture에서 50개 이하 `li`와 올바른 사용자 range가 렌더되는 실패 테스트를 작성한다.
- [x] 두 창에 걸친 compare selection과 내부 ID 비노출 render test를 작성한다.
- [x] focus request와 history identity 변경 초기화 component test를 작성한다.
- [x] 최소 구현 후 관련 UI/controller/build/package test를 실행한다.

## 10. Implementation Checklist

- [x] 순수 model test를 RED로 확인한다.
- [x] 최소 history window model을 구현한다.
- [x] React history list를 별도 window component로 추출한다.
- [x] 범위 상태, 이전/다음 action, disabled 경계를 연결한다.
- [x] focus ref/effect와 identity 변경 reset을 구현한다.
- [x] compare selection과 restore/current compare callback 회귀를 검증한다.
- [x] internal ID/경로/Git 용어 비노출을 검증한다.
- [x] 관련 테스트, desktop asset build, diff check를 실행한다.

## 11. Validation Checklist

- [x] 100개 이하는 기존처럼 전체 이력을 표시한다.
- [x] 101개 이상은 DOM 이력 항목이 최대 50개다.
- [x] 이전/다음 경계와 항목 추가/제거 보정이 결정적이다.
- [x] window 이동 뒤 keyboard focus가 사라지지 않는다.
- [x] 비교 선택과 compare 활성 상태가 window 이동으로 초기화되지 않는다.
- [x] visible/aria/title/DOM에 raw version identity가 추가되지 않는다.
- [x] 도메인/유스케이스/인프라 계층에 UI window 규칙이 누출되지 않는다.
- [x] 외부 설정, 전역 상태, 숨겨진 I/O가 없다.
- [x] 관련 테스트와 build가 통과한다.

## 12. Completion Report

- [x] 변경 파일: `document_history_window.ts`, authoring workbench, 한국어 catalog, action manifest, CSS, render/performance test와 release evidence를 갱신했다. 이력은 100개 초과 시 50개 고정 창을 사용하고 창 전환 후 첫 비교 선택 action으로 초점을 이동한다.
- [x] RED에서 누락 model과 200개 전체 렌더 실패를 확인한 뒤 GREEN에서 관련 Node 테스트 38개를 모두 통과했다.
- [x] 200개 fixture는 `data-history-entry` 50개만 렌더했고 서로 다른 창의 두 비교 선택을 유지했으며 `opaque-history-secret-*` identity를 DOM에 노출하지 않았다.
- [x] 성능 evidence에서 history combined p95는 28.105ms로 300ms 목표를 충족했다. 패키지 smoke는 p95 23ms, 오류 0, action 107개, durable readback 37회를 통과했다. 남은 핵심 간극은 background diff operation UI와 최종 current-source release gate다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표는 background diff operation UI와 최종 current-source release gate가 남아 있어 아직 달성되지 않았다.
- [x] 남은 Phase 5~8 간극 중 사용자가 대형 diff를 실제로 확인할 수 있게 하는 background diff operation UI를 먼저 선택했다.
- [x] 다음 태스크를 background diff의 기존 backend/command 경계 확인과 클라이언트 bridge라는 2~3개 기능의 독립 review 범위로 제한한다.
- [x] blocker가 없으므로 Task 083을 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 50개 window로 줄이면 이력 순서 또는 compare selection이 손실된다.
- [ ] focus를 안정적으로 복구할 semantic action이 없다.
- [ ] 테스트 환경에서 200개 fixture를 검증할 수 없다.
- [ ] AGENTS 원칙과 충돌한다.
