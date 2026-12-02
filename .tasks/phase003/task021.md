# Task 021. Graph 첨부 노드 Assets 이동

## 1. Task Purpose
- [x] Graph의 attachment node를 선택하거나 활성화했을 때 정확한 Assets route로 이동하게 한다.
- [x] `GRAPH-011`~`GRAPH-012`의 node summary와 type별 open action을 완성한다.
- [x] unresolved/external node는 지원되지 않는 open command를 표시하지 않는다.

## 2. Current Context
- [x] Graph DTO와 presenter는 attachment kind, safe label과 navigation capability를 제공한다.
- [x] exploration callback에 `onOpenAsset`이 있지만 Graph renderer/detail은 document만 호출한다.
- [x] attachment semantic open control이 보일 수 있으나 현재 activation callback은 아무 동작도 하지 않는다.

## 3. Scope
### Included
- [x] attachment node activation을 exact asset identity callback에 연결한다.
- [x] attachment detail에 `파일 열기` route action을 제공한다.
- [x] document/attachment/unresolved/external action capability를 테스트한다.
### Excluded
- [x] asset preview를 Graph 안에 중첩하지 않는다.
- [x] external URL 실행을 추가하지 않는다.
- [x] graph projection 데이터를 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] attachment renderer activation은 `onOpenAsset(assetId)`를 호출한다.
- [x] document activation은 기존 `onOpenDocument(documentId)`를 유지한다.
### Functional Unit 2
- [x] selected attachment detail은 safe label과 파일 열기 action을 표시한다.
- [x] unresolved/external detail은 open action을 표시하지 않는다.

## 5. Architecture Notes
- [x] React는 DTO capability를 표시하고 route 결정은 주입 callback에 맡긴다.
- [x] asset storage나 filesystem을 UI에서 직접 접근하지 않는다.
- [x] identity는 callback data에만 존재하고 visible label로 사용하지 않는다.

## 6. Configuration Rules
- [x] 설정 변경이 없다.

## 7. Logging Requirements
- [x] 로그 변경이 없다.

## 8. State Machine Requirements
- [x] 기존 Graph selection과 route transition을 사용한다.

## 9. TDD Plan
- [x] attachment selected/activated callback 실패 테스트를 먼저 작성한다.
- [x] unsupported kind action 부재를 검증한다.
- [x] 최소 구현 후 focused와 desktop 전체 테스트를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] type별 activation과 detail action을 구현한다.
- [x] action manifest와 조건부 action family를 갱신한다.
- [x] 관련 회귀를 실행한다.

## 11. Validation Checklist
- [x] attachment는 exact Assets route identity를 전달한다.
- [x] document 동작은 회귀하지 않는다.
- [x] unsupported node는 동작하지 않는 control을 노출하지 않는다.
- [x] 내부 identity는 visible text에 나타나지 않는다.

## 12. Completion Report
- [x] `react_exploration_surfaces.ts`가 attachment activation과 선택 상세의 `파일 열기`를 `onOpenAsset(assetId)`에 연결한다.
- [x] `react_topology_visual_host.ts`가 document와 attachment에만 종류별 semantic open action을 만들고 unresolved/external에는 만들지 않는다.
- [x] exploration action manifest와 conditional action family에 `open-graph-asset` 계약을 등록했다.
- [x] 실패 테스트에서 첨부 상세 action 부재를 확인한 뒤 최소 구현을 추가했다.
- [x] focused action/Graph/accessibility/source evidence 테스트 `35/35`가 통과했다.
- [x] 데스크톱 asset build와 전체 TypeScript 테스트 `480/480`이 통과했다.
- [x] `git diff --check`가 통과했다.

## 13. Next Task Decision Hook
- [x] 완료 후 Graph action/freshness/pagination의 다음 공백을 선정한다.
- [x] `GRAPH-001`~`GRAPH-017`의 구현 증거를 durable projection과 package journey 기준으로 재감사하는 것을 다음 작업으로 선정한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
