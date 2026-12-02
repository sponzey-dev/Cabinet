# Task 041. 문서 로컬 지식 지도 실데이터 연결

## 1. Task Purpose

- [x] 문서 편집 화면의 장식용 관계도 대신 현재 문서를 중심으로 조회한 실제 로컬 지식 지도를 표시한다.
- [x] `.tasks/plan.md` Phase 6의 "decorative topology 금지"와 전역/로컬 그래프의 renderer 공유 목표에 기여한다.
- [x] 완료 후 문서 화면에서 관계 노드를 선택하고 연결 문서를 열며 실패한 projection을 복구할 수 있어야 한다.

## 2. Current Context

- [x] Task 036~040에서 Sigma renderer, ForceAtlas2 worker, lifecycle, 성능, drag/pin을 검증했다.
- [x] 전역 Graph 화면은 `DesktopGraphSurfaceSnapshot`과 `ReactTopologyVisualHost`를 사용한다.
- [x] 문서 화면의 `renderAuthoringKnowledgeMap`은 실제 데이터가 없는 CSS 점·선만 출력한다.
- [x] 현재 범위는 macOS 개인용 로컬 앱이며 서버/SaaS/협업 기능을 추가하지 않는다.

## 3. Scope

### Included

- [x] 문서 route 진입 시 현재 document id를 중심으로 local graph query를 실행한다.
- [x] authoring workbench가 graph snapshot을 presentation input으로 받아 실제 topology host와 상태 overlay를 렌더링한다.
- [x] node 선택, 문서 열기, retry/repair action을 기존 controller/usecase callback에 연결한다.

### Excluded

- [x] 전역 graph pagination과 서버 graph를 변경하지 않는다.
- [x] 로컬 graph 카메라 설정을 영속 저장하지 않는다.
- [x] depth/direction/kind 전체 필터와 attachment detail navigation은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1. Local graph route query

- [x] 입력은 active Document route의 document id이며 출력은 generation이 일치하는 local `DesktopGraphSurfaceSnapshot`이다.
- [x] document id가 없으면 Empty로 종료하고 transport를 호출하지 않는다.
- [x] stale generation 결과는 현재 snapshot을 덮어쓰지 않는다.

### Functional Unit 2. Real topology presentation

- [x] Ready/Stale graph는 실제 renderer model, canvas host, semantic node list로 표현한다.
- [x] Loading/Empty/Failed/Repairing 상태를 사용자 문구와 명시적 action으로 표현한다.
- [x] 마지막 유효 graph가 있으면 Loading/Stale/Repairing 중에도 시각화를 유지한다.

### Functional Unit 3. Node actions

- [x] node click은 renderer-neutral selection callback을 호출한다.
- [x] navigable document activation은 기존 document route open callback을 호출한다.
- [x] retry와 repair는 기존 graph controller 경계를 통해 실행한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop adapter/presentation 및 composition root로 제한한다.
- [x] graph query 결정은 controller, 외부 command 호출은 기존 transport adapter, 렌더링은 React presentation이 담당한다.
- [x] presentation은 transport나 파일시스템을 직접 import하지 않는다.
- [x] domain/usecase는 React, Sigma, route 타입에 의존하지 않는다.
- [x] `ReactTopologyVisualHost`와 renderer/layout port를 전역/로컬 화면이 공유한다.

## 6. Configuration Rules

- [x] 새 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] 기존 bootstrap에서 주입된 desktop/projection client만 composition root에서 사용한다.
- [x] 런타임 설정 재조회나 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상 선택/탐색 로그는 추가하지 않는다; 기존 유스케이스 실패 처리만 유지한다.

### Field Debug Log

- [x] 기본 비활성 정책을 유지하며 문서 제목, 본문, node id를 새로 기록하지 않는다.

### Development Log

- [x] 임시 console 출력 없이 test assertion과 browser evidence로 검증한다.

## 8. State Machine Requirements

- [x] graph controller의 `Idle -> Loading -> Ready|Empty|Stale|Failed`와 `Stale|Failed -> Repairing -> Ready|Failed` 상태를 재사용한다.
- [x] UI boolean 조합으로 query 상태를 재구현하지 않는다.
- [x] renderer lifecycle은 기존 orchestrator 상태 전이를 재사용한다.

## 9. TDD Plan

- [x] 장식용 map 부재와 actual topology host/semantic nodes/state action을 요구하는 실패 테스트를 먼저 작성한다.
- [x] Document route가 current document id로 local graph를 요청하는 composition contract 테스트를 작성한다.
- [x] 최소 presentation wiring 후 전체 local desktop test를 실행한다.

## 10. Implementation Checklist

- [x] authoring workbench 테스트를 먼저 실패시킨다.
- [x] graph snapshot/options/callback 계약을 presentation에 추가한다.
- [x] decorative map markup과 CSS를 제거하고 실제 topology surface를 렌더링한다.
- [x] Document route graph load 및 actions를 composition root에 연결한다.
- [x] 관련 단위 테스트, asset build, visual baseline, diff check를 실행한다.

## 11. Validation Checklist

- [x] 실제 graph node label은 표시되며 내부 ID와 파일 경로는 사용자 UI에 노출되지 않는다.
- [x] 장식용 `.map-dot`/`.map-spoke` markup이 남지 않는다.
- [x] graph가 없는 문서는 명시적 empty state를 표시한다.
- [x] 실패 상태는 retry 또는 repair action을 제공한다.
- [x] domain/usecase 의존 방향과 runtime config 정책을 위반하지 않는다.

## 12. Completion Report

- [x] `react_document_authoring_workbench.ts`, `desktop_entry.ts`, `styles.css`와 authoring/composition 테스트를 변경했다. focused 28/28와 전체 desktop 376/376 테스트, asset build, `attachment_topology_visual_baseline` 및 `git diff --check`가 통과했다.
- [x] Phase 6의 다음 우선순위는 local query filter, 선택 상세/recenter, attachment node action이며 Task 042로 이어간다.

## 13. Next Task Decision Hook

- [x] 실데이터 local graph가 검증되어 local query control과 선택 상세를 Task 042로 정의한다.
- [x] renderer와 route lifecycle 회귀가 없음을 전체 테스트 및 브라우저 시각 기준으로 확인했다.

## 14. Stop Conditions

- [ ] current document id를 composition root에서 안전하게 얻을 수 없다.
- [ ] local graph transport 계약 변경이 domain 오염을 요구한다.
- [ ] 실제 renderer를 테스트할 browser/runtime이 없다.
