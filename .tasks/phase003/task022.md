# Task 022. 패키지 Graph 첨부 관계 교차 메뉴 검증

## 1. Task Purpose
- [x] 실제 패키지 여정에서 문서에 연결한 첨부가 local/global Graph의 `attachment_reference`로 나타나는지 검증한다.
- [x] Graph 첨부 노드의 열기 action이 같은 asset을 선택한 Assets route로 이동하는지 검증한다.
- [x] `GRAPH-005`~`GRAPH-012`의 첨부 관계 증거를 durable readback과 연결한다.

## 2. Current Context
- [x] task021에서 Graph attachment activation과 detail action을 `onOpenAsset(assetId)`에 연결했다.
- [x] native restart 테스트는 attachment projection을 검증하지만 실제 패키지 UI 여정은 문서 링크만 Graph에서 검증한다.
- [x] 현재 asset import와 document association은 Graph 여정 뒤에 실행되어 기존 Graph package evidence에 포함될 수 없다.
- [x] Canvas relation의 package Graph 수렴은 Phase 5에서 Canvas mutation과 함께 검증한다.

## 3. Scope
### Included
- [x] asset association 완료 후 local Graph의 attachment edge와 safe label을 검증한다.
- [x] global Graph의 같은 attachment edge를 검증한다.
- [x] Graph attachment open action이 exact Assets detail readback으로 이어지는지 검증한다.
### Excluded
- [x] attachment bytes, 원본 경로와 내부 operation identity를 UI 증거에 기록하지 않는다.
- [x] Canvas relation projection을 이번 태스크에 섞지 않는다.
- [x] Graph domain, projection schema와 asset 저장 생명주기를 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 문서 attachment association을 입력으로 local Graph를 조회한다.
- [x] source document와 attachment node 사이의 `attachment_reference`를 출력 증거로 확인한다.
- [x] edge 또는 safe label이 없으면 명시적 package failure stage로 실패한다.
### Functional Unit 2
- [x] global mode로 전환해 같은 attachment edge를 확인한다.
- [x] pagination/session cap을 우회하는 fixture 전용 조회를 만들지 않는다.
- [x] global query가 실패하거나 stale이면 기존 bounded recovery 절차를 사용한다.
### Functional Unit 3
- [x] attachment node를 선택하고 `open-graph-asset`을 실행한다.
- [x] Assets detail의 selected identity와 Ready state가 같은 asset인지 readback한다.
- [x] 사용자 표시에는 safe filename/label만 사용하고 identity를 텍스트로 출력하지 않는다.

## 5. Architecture Notes
- [x] 변경 계층은 packaged UI acceptance orchestration과 report adapter로 제한한다.
- [x] Graph/Asset usecase는 기존 command와 route callback을 그대로 사용한다.
- [x] DOM의 opaque identity는 automation selector와 callback payload에만 사용한다.
- [x] filesystem, DB와 asset bytes를 UI smoke에서 직접 읽지 않는다.

## 6. Configuration Rules
- [x] 새 외부 설정이나 환경 값이 없다.
- [x] 기존 bootstrap의 timeout, graph limits와 package profile을 그대로 사용한다.

## 7. Logging Requirements
### Product Log
- [x] 새 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] 새 Field Debug Log를 추가하지 않는다.
### Development Log
- [x] package evidence에는 boolean/count와 stable failure stage만 기록하고 label, path와 identity는 기록하지 않는다.

## 8. State Machine Requirements
- [x] 기존 packaged smoke state와 Graph route generation을 사용한다.
- [x] attachment local verified -> global verified -> route verified 순서를 명시적 evidence state 또는 순차 guard로 검증한다.
- [x] 중간 실패를 성공 report로 기록하지 않는다.

## 9. TDD Plan
- [x] package graph attachment 증거 순서와 report 필수값 실패 테스트를 먼저 작성한다.
- [x] local/global edge와 exact Assets route 검증을 최소 구현한다.
- [x] focused source tests와 native package/Graph/Canvas 회귀를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] cross-surface package workflow에 Graph attachment 검증을 추가한다.
- [x] report parser/manifest가 증거 누락을 fail-closed하도록 갱신한다.
- [x] build, 실제 package smoke와 관련 회귀를 실행한다.

## 11. Validation Checklist
- [x] local/global Graph가 실제 attachment association edge를 표시한다.
- [x] Graph 첨부 action이 정확한 Assets detail을 연다.
- [x] visible UI와 evidence에 내부 identity, path와 원문 bytes가 없다.
- [x] stale generation과 기존 Graph recovery 계약을 우회하지 않는다.

## 12. Completion Report
- [x] 패키지 smoke에 attachment local/global edge, safe label, exact Assets route guard와 안정적인 실패 코드를 추가했다.
- [x] asset association 성공 직후 current document projection을 reindex/worker 순서로 동기화하는 명시적 상태머신을 연결했다.
- [x] available attachment node를 local/global Graph 모두에서 이동 가능하게 통일했다.
- [x] 실제 smoke에서 드러난 backup restore 파생 projection 공백을 수정해, restore queue 처리와 current reconcile이 끝난 뒤에만 `Completed`를 유지하게 했다.
- [x] 복원 시 같은 current version의 과거 실패 projection을 reset하는 TDD 계약을 추가했다.
- [x] 실행 결과: package smoke action 118, durable readback 43, visual artifact 40, screenshot 30, performance 200 samples p95 25ms/error 0.
- [x] 회귀 결과: TypeScript 24/24, restore rebuild 2/2, backup runtime 4/4, upgrade/restore E2E 1/1, Canvas 9/9, global Graph 4/4, local Graph 5/5, package contract 25/25.
- [x] 남은 위험: `attachment_restart_readback_verified=false`는 initial smoke 보고서의 후속 restart 단계 필드이며 이번 initial package 목표에는 포함되지 않는다. 독립 restart smoke가 요구되는 release gate에서 별도로 실행한다.

## 13. Next Task Decision Hook
- [x] 완료 후 `GRAPH-001`~`GRAPH-017`의 남은 package/renderer 증거를 재평가했다.
- [x] Phase 4 package/renderer 증거가 충족되어 Phase 5의 첫 Canvas catalog 공백을 다음 후보로 선정했다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] package report wire 변경이 native 호환성 결정을 요구한다.
