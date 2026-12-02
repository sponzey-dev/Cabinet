# Task 015. 문서 내부 기존 파일 연결 선택기

## 1. Task Purpose

- [x] 문서 편집 화면을 떠나지 않고 로컬 파일 보관함의 기존 자산을 현재 문서에 연결하게 한다.
- [x] `.tasks/plan.md` Phase 2, `ATT-002`, 문서 UI에서 모든 기본 첨부 작업 완료 목표에 기여한다.
- [x] 완료 후 사용자는 안전한 메타데이터 검색, 선택, 연결, 문서 첨부 readback을 하나의 bounded dialog에서 수행해야 한다.

## 2. Current Context

- [x] workspace asset list와 compare-and-set link controller 계약은 존재하고 단위 테스트된다.
- [x] 현재 문서 inspector의 `전체 파일 보관함`은 Assets route로 이동하여 문서 작업 맥락을 끊는다.
- [x] 하나의 asset snapshot을 workspace/document 조회에 재사용하면 문서 첨부 목록에 workspace 전체 파일이 섞일 수 있다.
- [x] 기존 파일 연결에는 바이너리 재가져오기나 경로/해시/내부 ID 노출이 필요하지 않다.

## 3. Scope

### Included

- [x] document snapshot과 분리된 chooser snapshot 및 open/close lifecycle을 추가한다.
- [x] 안전한 파일명 메타데이터 검색, 선택, 빈/실패/loading 상태를 가진 bounded dialog를 추가한다.
- [x] 선택된 기존 자산을 current revision guard로 연결하고 document attachment readback 후 dialog를 닫는다.

### Excluded

- [x] 바이너리 복사, 외부 서버 검색, 폴더 탐색을 추가하지 않는다.
- [x] Assets route 자체를 제거하거나 재설계하지 않는다.
- [x] 서버 멀티 사용자와 다른 OS 지원을 활성화하지 않는다.

## 4. Functional Units

### Functional Unit 1. Isolated chooser lifecycle

- [x] 입력은 current document identity와 별도 workspace asset query snapshot이다.
- [x] 열기 시 최대 200개 safe metadata page를 조회하고 document attachment snapshot은 변경하지 않는다.
- [x] 닫기와 route/document 변경은 chooser state를 폐기한다.
- [x] 조회 실패는 dialog 안에서 재시도 가능하고 편집 화면은 유지한다.

### Functional Unit 2. Safe metadata filtering and selection

- [x] 검색 입력은 trim/lowercase한 파일명과 안전 label에만 적용한다.
- [x] 결과는 파일명, 형식, 크기만 표시하고 asset ID, path, hash, version token은 표시하지 않는다.
- [x] 선택 전 연결 버튼은 disabled이고 empty/no-match 상태를 구분한다.
- [x] Escape/닫기 후 트리거로 focus를 복원한다.

### Functional Unit 3. Revision-guarded link and readback

- [x] 선택 자산과 현재 document ID를 `linkDesktopSelectedAsset`에 전달한다.
- [x] current version 조회, operation ID, link, document asset readback 순서를 유지한다.
- [x] 성공 시 document snapshot을 새 readback으로 교체하고 chooser를 닫는다.
- [x] 실패 시 dialog를 유지하고 사용자용 실패 상태를 표시하며 중복 연결을 막는다.

## 5. Architecture Notes

- [x] document attachment state와 workspace chooser query state를 별도 snapshot으로 유지한다.
- [x] React는 filtering/presentation과 callback만 담당하고 link 규칙을 복제하지 않는다.
- [x] controller는 기존 query/import ports만 사용하며 Tauri invoke를 직접 호출하지 않는다.
- [x] dependency direction은 entry adapter -> controller/usecase contract 방향을 유지한다.
- [x] 외부 파일시스템 접근과 바이너리 I/O는 이 task에 없다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] workspace page limit은 기존 immutable controller policy 200을 유지한다.
- [x] runtime 중 설정 변경과 숨겨진 환경 조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] dialog open/search/selection을 기록하지 않고 기존 association terminal log 경계를 유지한다.

### Field Debug Log

- [x] 기본 비활성이고 query/file name을 기록하지 않는다.

### Development Log

- [x] fake query/link 호출을 테스트에서만 관찰하고 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] chooser는 `Closed -> Loading -> Ready | Empty | Failed -> Linking -> Closed | Failed`로 표현한다.
- [x] boolean 조합 대신 explicit open과 query/mutation snapshot으로 각 전이를 판별한다.
- [x] stale query/link completion은 generation/document identity가 다르면 무시한다.
- [x] 실패 후 retry는 같은 선택을 중복 연결하지 않는다.

## 9. TDD Plan

- [x] chooser reducer/lifecycle RED tests를 먼저 작성한다.
- [x] dialog safe filtering, selection, empty/failure, focus contract RED tests를 먼저 작성한다.
- [x] entry wiring이 별도 snapshot과 기존 link/readback controller를 사용하는 contract RED test를 작성한다.
- [x] 최소 구현 후 focused tests와 desktop asset build를 실행한다.

## 10. Implementation Checklist

- [x] failing tests를 추가하고 RED를 확인한다.
- [x] chooser state와 stale completion guard를 구현한다.
- [x] dialog component와 bounded CSS를 구현한다.
- [x] entry의 open/retry/select/link/close callbacks를 연결한다.
- [x] 성공 readback을 document asset snapshot에 반영한다.
- [x] focused suites와 production asset build를 실행한다.

## 11. Validation Checklist

- [x] chooser open이 문서 첨부 snapshot을 workspace scope로 바꾸지 않는다.
- [x] safe metadata 검색과 no-match/empty/failure가 구분된다.
- [x] 내부 ID, path, hash, version token이 visible markup에 없다.
- [x] 연결은 current version guard와 operation ID를 사용한다.
- [x] 성공 후 현재 문서 첨부 목록에서 즉시 확인된다.
- [x] 실패 후 dialog가 유지되고 재시도 가능하다.
- [x] 기존 picker/drop/preview/unlink/repair 테스트가 회귀하지 않는다.

## 12. Completion Report

- [x] 별도 `document_asset_library_state.ts`, bounded chooser dialog, entry open/retry/select/link/close wiring을 구현했다.
- [x] RED 3/3 실패를 확인한 뒤 focused 4/4, 관련 회귀 55/55, `node scripts/build_desktop_assets.mjs` 성공을 확인했다.
- [x] 명시적 선택, stale generation 무시, current revision guarded link, document readback, visible ID/path 비노출을 검증했다.
- [x] 첫 200개 이후 `nextCursor` pagination은 아직 chooser에 연결되지 않았고 Phase 2 exit gate 전에 후속 task로 완료해야 한다.

## 13. Next Task Decision Hook

- [x] Phase 2 exit gate에서 chooser pagination과 route-remount/restart 결손을 확인했다.
- [x] 가장 높은 우선순위인 bounded chooser pagination을 다음 task로 선택했다.
- [x] cursor query/append, dialog load-more, stale pagination 검증의 3개 기능으로 제한한다.
- [x] AGENTS.md와 macOS local-only 범위를 확인했다.

## 14. Stop Conditions

- [ ] document와 chooser state를 분리할 수 없다.
- [ ] 기존 link contract가 current revision/readback을 보장하지 않는다.
- [ ] focus/privacy/build를 검증할 수 없다.
- [ ] 외부 권한이나 사용자 결정이 필요하다.
