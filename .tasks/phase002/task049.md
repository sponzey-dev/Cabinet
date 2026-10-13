# Task 049. 외부 링크 opt-in 필터와 preference migration

## 1. Task Purpose
- [x] 외부 링크 노드를 기본 숨김으로 두고 사용자가 명시적으로 표시할 수 있게 한다.
- [x] Phase 6의 node-kind filters와 external default-hidden 목표를 완성한다.
- [x] 선택값을 workspace preference에 저장하고 기존 schema를 안전하게 migration한다.

## 2. Current Context
- [x] unresolved와 attachment 필터는 있으나 external 필터가 없다.
- [x] preference schema v1에는 external 항목이 없다.
- [x] visual filter helper가 safe label 검색과 edge completeness를 담당한다.

## 3. Scope
### Included
- [x] `includeExternal` visual filter를 local/global에 공유한다.
- [x] compact external toggle과 accessible action을 추가한다.
- [x] preference v2를 정의하고 v1을 `includeExternal=false`로 migration한다.
### Excluded
- [x] native graph query 계약과 domain을 변경하지 않는다.
- [x] 외부 URL 원문을 표시하거나 저장하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] false일 때 external node와 dangling edge를 제거하고 true일 때 safe display node를 유지한다.
- [x] local/global이 같은 controlled state를 사용한다.
### Functional Unit 2
- [x] v1 load는 v2로 migration하고 unknown version은 default로 fail closed한다.
- [x] native/TS default는 external false로 일치한다.
- [x] toggle 저장 실패가 현재 session 표시를 되돌리지 않는다.

## 5. Architecture Notes
- [x] visual filter는 presentation helper, persistence는 existing preference port에 둔다.
- [x] external URL/identity는 preference에 포함하지 않는다.

## 6. Configuration Rules
- [x] built-in default와 app-data settings만 사용한다.

## 7. Logging Requirements
- [x] URL과 toggle을 로그에 기록하지 않는다.

## 8. State Machine Requirements
- [x] existing preference generation/save lifecycle을 재사용한다.

## 9. TDD Plan
- [x] filter false/true와 edge completeness test를 먼저 작성한다.
- [x] v1 migration/v2 round-trip/unknown version tests를 먼저 작성한다.
- [x] local/global control SSR과 action contract test를 먼저 작성한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] schema, native DTO, visual filter와 controls를 구현한다.
- [x] 전체 회귀, native test, build, visual gate, diff check를 실행한다.

## 11. Validation Checklist
- [x] 기본 UI에 external node가 없다.
- [x] toggle 후 external node가 나타나고 route 이동에도 유지된다.
- [x] v1 파일이 startup을 막지 않는다.
- [x] URL/internal ID가 저장 또는 노출되지 않는다.

## 12. Completion Report
- [x] 변경: visual external filter, local/global controls, preference v2 migration, native DTO와 action manifests를 갱신했다.
- [x] 검증: focused 63/63, native 3/3, desktop 전체 399/399, build, Phase 015 visual baseline, validator 4/4, diff check를 통과했다.

## 13. Next Task Decision Hook
- [x] 통과했으므로 `task050`에서 Phase 6 exit gate와 Phase 7 release evidence를 재평가한다.

## 14. Stop Conditions
- [ ] 외부 링크 표시를 위해 URL 원문 저장이 필요하다.
