# Task 055. 홈 지식 지도를 실제 Graph projection에 연결

## 1. Task Purpose

- [x] 홈의 `내 지식 지도`가 고정 장식 데이터가 아니라 실제 전역 Graph projection을 표시하게 한다.
- [x] `.tasks/plan.md`의 `GRF-001`, `GRF-002`, `GRF-003`, `UX-002` 목표를 홈 경로까지 확장한다.
- [x] 완료 후 홈에서 현재 문서 제목과 관계 수를 확인하고 문서 노드로 이동할 수 있어야 한다.

## 2. Current Context

- [x] 전체 Graph 화면은 authoritative global graph query와 topology renderer를 사용한다.
- [x] 홈 지도는 `문서`, `검색`, `연결`, `그래프`, `Cabinet` 고정 문자열만 렌더링한다.
- [x] 홈 진입 시 workspace home projection만 조회하고 global graph query는 실행하지 않는다.
- [x] 내부 ID와 원본 경로를 사용자 UI에 표시하지 않는 기존 정책을 유지한다.

## 3. Scope

### Included

- [x] 홈 진입 시 기존 global graph port를 통해 bounded projection을 조회한다.
- [x] 실제 노드 제목과 연결을 compact knowledge map으로 표시한다.
- [x] Loading, Empty, Failed 상태와 재시도 및 문서 열기 동작을 연결한다.

### Excluded

- [x] Graph 저장 형식, projection 생성 규칙, 서버 기능을 변경하지 않는다.
- [x] 전체 Graph 화면의 renderer와 preference 계약을 변경하지 않는다.
- [x] deferred platform 범위를 활성화하지 않는다.

## 4. Functional Units

### Functional Unit 1. 홈 Graph 조회

- [x] 입력은 Home route 진입이며 출력은 `DesktopGraphSurfaceSnapshot`이다.
- [x] 기존 `runGraphQuery({ scope: "global" })` 경계를 재사용한다.
- [x] 조회 실패는 stable user-facing state로 전달하고 raw error를 노출하지 않는다.

### Functional Unit 2. 실제 compact topology

- [x] snapshot의 safe label과 edge만 사용해 최대 6개 노드의 관계를 표시한다.
- [x] 내부 document/edge identity는 React key와 callback closure에서만 사용한다.
- [x] 문서 노드 활성화는 기존 `openDocument` 유스케이스 진입점으로 연결한다.

### Functional Unit 3. 정직한 상태 및 회귀 검증

- [x] Loading, Empty, Failed 상태를 가짜 노드 없이 표시한다.
- [x] 실패 상태의 재시도는 global graph query를 다시 실행한다.
- [x] 렌더, wiring, exposure, package smoke를 검증한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop adapter/composition과 React presentation으로 제한한다.
- [x] Domain과 UseCase는 변경하지 않고 기존 global graph port를 소비한다.
- [x] 외부 I/O는 Tauri global graph transport 뒤에 유지한다.
- [x] UI는 graph snapshot을 명시적 인자로 받으며 전역 저장소나 환경 값을 조회하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정과 환경 변수를 추가하지 않는다.
- [x] bootstrap 이후 graph client를 기존 composition root에서 명시적으로 사용한다.
- [x] 런타임 설정 변경과 숨겨진 설정 조회를 추가하지 않는다.

## 7. Logging Requirements

- [x] Product Log는 기존 global graph query 결과 로그를 재사용하고 UI 중복 로그를 추가하지 않는다.
- [x] Field Debug Log와 Development Log를 추가하지 않는다.
- [x] 제목, 내부 ID, 경로, Graph 원문을 로그에 기록하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 만들지 않고 기존 `Idle -> Loading -> Ready|Empty|Failed` controller 상태를 사용한다.
- [x] Home 재진입과 stale async generation guard를 검증한다.

## 9. TDD Plan

- [x] authoritative labels/counts, identity 비노출, 상태별 렌더 테스트를 먼저 추가한다.
- [x] 현재 고정 장식 구현에서 테스트 실패를 확인한다.
- [x] 최소 presentation 및 entry wiring 구현 후 focused test를 통과시킨다.
- [x] exposure와 관련 전체 desktop test를 통과시킨다.

## 10. Implementation Checklist

- [x] 실패 테스트를 먼저 작성한다.
- [x] 홈 element option에 graph snapshot과 retry callback을 명시한다.
- [x] 실제 노드/edge presentation을 구현한다.
- [x] Home route effect와 callback을 연결한다.
- [x] CSS를 실제 compact topology와 상태 UI에 맞춘다.
- [x] 모든 관련 테스트와 package smoke를 실행한다.

## 11. Validation Checklist

- [x] 실제 문서 제목과 링크 수가 홈에 표시된다.
- [x] 내부 ID, 경로, raw error가 표시되지 않는다.
- [x] 빈/실패 상태에 가짜 데이터가 표시되지 않는다.
- [x] 문서 노드와 전체 화면/재시도 동작이 연결된다.
- [x] p95 300ms 조회 목표를 기존 bounded global query로 유지한다.
- [x] 환경 값과 외부 I/O 경계가 AGENTS.md를 준수한다.

## 12. Completion Report

- [x] `react_workspace_home.ts`, `desktop_entry.ts`, graph controller, action manifest와 CSS가 실제 global Graph snapshot, 최대 6개 compact node, 실제 edge, 상태/재시도/문서 열기를 사용하도록 변경됐다.
- [x] `node --test ...desktop_graph_controller... ...desktop_entry... ...desktop_react_home...` 결과 19/19가 통과했고, 관련 desktop/exposure/visual 검증도 통과했다.
- [x] 현재 통합 명령인 `npm run run:desktop-tauri-build`에 해당하는 debug Tauri app bundle 생성이 통과했다.
- [x] 실제 profile은 7개 항목과 0개 실제 연결을 표시한다. 현재 문서 5개의 첫 줄이 실제로 `Untitled Document`이므로 동일 라벨은 projection 오류가 아니며 후속 사용자 편집으로 변경된다.

## 13. Next Task Decision Hook

- [x] 실제 사용자 profile에서 홈 지도가 durable graph data를 표시하는지 확인한다.
- [x] plan 목표가 다시 충족되면 추가 task를 생성하지 않는다.
- [x] projection 자체 누락을 확인해 Task 056을 생성하고 완료했다.

## 14. Stop Conditions

- [ ] 사용자 profile graph projection이 손상되어 별도 복구 결정이 필요하다.
- [ ] package 실행 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] AGENTS.md와 충돌하는 새 요구사항이 발견된다.
