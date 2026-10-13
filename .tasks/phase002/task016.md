# Task 016. 기존 파일 선택기 bounded pagination

## 1. Task Purpose

- [x] 200개를 넘는 로컬 파일 보관함에서도 문서 내부 chooser가 다음 metadata page를 안전하게 불러오게 한다.
- [x] `.tasks/plan.md` Phase 2의 workspace asset pagination 요구와 p95 300ms bounded query 원칙에 기여한다.
- [x] 완료 후 기존 결과와 선택을 유지하면서 명시적 `더 불러오기`로 다음 page를 병합해야 한다.

## 2. Current Context

- [x] Task 015는 첫 bounded page, 검색, 선택, guarded link를 완성했다.
- [x] transport는 opaque `nextCursor`를 지원하지만 controller가 cursor를 다음 요청에 전달하지 않는다.
- [x] cursor는 내부 query state이며 visible UI에 노출하면 안 된다.
- [x] page completion은 chooser generation과 document identity로 stale 여부를 판별해야 한다.

## 3. Scope

### Included

- [x] workspace asset next-page request와 stable deduplicating append controller를 추가한다.
- [x] chooser에 `LoadingMore` 전이와 기존 결과/선택 보존을 추가한다.
- [x] dialog와 entry에 명시적 더 불러오기 action, loading/disabled 상태를 연결한다.

### Excluded

- [x] 무한 스크롤과 background prefetch를 추가하지 않는다.
- [x] cursor 값을 visible DOM, 로그, URL에 넣지 않는다.
- [x] 서버 검색과 보관함 schema를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Cursor query and append

- [x] next cursor가 있을 때만 generation을 증가시켜 next-page Loading을 만든다.
- [x] query port에 cursor와 limit 200을 명시적으로 전달한다.
- [x] asset identity 기준으로 중복 제거하고 기존 순서 뒤에 새 항목을 추가한다.
- [x] 응답의 새 next cursor를 보존하고 stale generation은 무시한다.

### Functional Unit 2. Chooser pagination state

- [x] `Ready -> LoadingMore -> Ready | Failed` 전이를 추가한다.
- [x] LoadingMore 동안 기존 page와 selected asset을 보존한다.
- [x] 실패 시 기존 page를 보존하고 재시도 가능한 Failed 상태를 반환한다.
- [x] close/document change는 pending page completion을 무시한다.

### Functional Unit 3. Bounded UI action

- [x] next cursor가 있을 때만 `더 불러오기`를 표시한다.
- [x] LoadingMore 동안 버튼을 disable하고 기존 목록을 계속 표시한다.
- [x] cursor와 asset ID는 visible markup에 표시하지 않는다.
- [x] append 후 현재 search query를 병합 결과에 다시 적용한다.

## 5. Architecture Notes

- [x] pagination 정책은 controller/query adapter에 있고 React는 action/state만 표시한다.
- [x] cursor는 opaque boundary value로 취급하고 domain 규칙에 넣지 않는다.
- [x] 외부 조회는 기존 `listWorkspaceAssets` port에서만 수행한다.
- [x] document attachment snapshot과 chooser snapshot 분리를 유지한다.

## 6. Configuration Rules

- [x] page limit 200은 기존 immutable 기본값을 유지한다.
- [x] 환경 변수와 외부 설정을 추가하지 않는다.
- [x] runtime 중 pagination 설정을 변경하지 않는다.

## 7. Logging Requirements

- [x] Product Log에 page action/query/cursor를 기록하지 않는다.
- [x] Field Debug Log는 기본 비활성이며 cursor/query/filename을 기록하지 않는다.
- [x] Development 검증은 fake query request와 결과 수만 관찰한다.

## 8. State Machine Requirements

- [x] `Ready -> LoadingMore -> Ready | Failed`를 명시적으로 구현한다.
- [x] duplicate click은 같은 cursor에 대한 두 요청을 만들지 않는다.
- [x] stale completion은 상태를 변경하지 않는다.
- [x] terminal link operation과 pagination operation을 섞지 않는다.

## 9. TDD Plan

- [x] cursor 전달, append 순서, dedupe, stale completion RED tests를 먼저 작성한다.
- [x] chooser LoadingMore/select preservation RED tests를 먼저 작성한다.
- [x] dialog action과 entry wiring RED tests를 먼저 작성한다.
- [x] 최소 구현 후 관련 suite와 production build를 실행한다.

## 10. Implementation Checklist

- [x] RED를 확인한다.
- [x] controller next-page request/load/merge를 구현한다.
- [x] chooser LoadingMore transition을 구현한다.
- [x] UI action과 entry callback을 연결한다.
- [x] focused tests와 desktop asset build를 실행한다.

## 11. Validation Checklist

- [x] query request는 opaque cursor와 limit을 전달한다.
- [x] 기존 항목, 순서, 선택이 유지되고 duplicate identity가 없다.
- [x] stale/duplicate completion이 UI를 덮어쓰지 않는다.
- [x] cursor와 내부 ID가 visible markup에 없다.
- [x] picker/drop/link/unlink 회귀 테스트가 통과한다.

## 12. Completion Report

- [x] asset controller cursor/merge, chooser `LoadingMore`, dialog/entry `더 불러오기` wiring을 추가했다.
- [x] RED 4/4 실패 후 focused 4/4, 관련 회귀 57/57, production desktop asset build 성공을 확인했다.
- [x] 200개 bounded request, identity dedupe, selection/page 보존, stale/duplicate 차단, cursor/ID 비노출을 검증했다.
- [x] 다음 Phase 2 결손은 active operation route-remount와 restart readback, terminal mutation의 history/graph freshness 동기화다.

## 13. Next Task Decision Hook

- [x] route-remount/restart readback과 history/graph refresh를 재평가했다.
- [x] active operation route-remount readback을 다음 최우선 task로 선택했다.
- [x] TDD와 operation recovery/query/UI resume의 3개 기능으로 제한해 즉시 실행한다.

## 14. Stop Conditions

- [ ] transport cursor 계약을 안전하게 사용할 수 없다.
- [ ] append가 existing selection/readback을 보존할 수 없다.
- [ ] 테스트/build 환경이 없다.
