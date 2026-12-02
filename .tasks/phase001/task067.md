# Task 067. Cursor-based document history pagination UI

## 1. Task Purpose
- [x] 이미 전달되는 opaque history cursor를 authoring state와 UI에 연결한다.
- [x] `.tasks/plan.md` Phase 3/5의 cursor pagination, 누적 목록, stale response 방지 목표에 기여한다.
- [x] 완료 후 사용자는 기존 이력을 잃지 않고 50개 단위로 이전 이력을 계속 불러올 수 있어야 한다.

## 2. Current Context
- [x] version store/usecase/native/client transport는 cursor와 nextCursor를 지원한다.
- [x] desktop entry 초기 이력 조회는 nextCursor를 버리고 limit 20을 사용한다.
- [x] workbench에는 load-more action과 LoadingMore/부분 실패 상태가 없다.
- [x] presenter는 revisionNumber가 있어도 page-local index로 `버전 N`을 만들어 중복 label 위험이 있다.

## 3. Scope
### Included
- [x] initial page size를 50으로 고정하고 nextCursor를 workbench state에 보존한다.
- [x] load-more가 기존 entries를 deduplicate 누적하고 실패 시 기존 목록과 cursor를 유지한다.
- [x] revisionNumber 기반 label, LoadingMore/Empty/부분 실패 렌더와 action manifest를 연결한다.
### Excluded
- [x] 100개 초과 virtualization은 후속 UI 성능 태스크로 넘긴다.
- [x] 두 과거 버전 선택과 restore 상태 분리는 후속 태스크로 넘긴다.
- [x] cursor 내부 구조를 파싱하거나 화면에 표시하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] presenter는 valid revisionNumber를 `버전 N`에 사용하고 legacy entry만 fallback ordinal을 사용한다.
- [x] 페이지가 달라도 같은 revision은 같은 label을 가진다.
- [x] cursor/version token은 text/aria/title에 표시하지 않는다.
### Functional Unit 2
- [x] entry initial load는 limit 50, no cursor이며 response generation/document guard를 적용한다.
- [x] load-more는 현재 nextCursor를 opaque input으로 보내고 같은 cursor 응답만 반영한다.
- [x] 중복 version token은 새 항목을 추가하지 않고 기존 순서를 유지한다.
### Functional Unit 3
- [x] UI는 nextCursor가 있을 때 `이전 이력 더 보기`를 표시한다.
- [x] LoadingMore 동안 action을 비활성화하고 기존 목록을 유지한다.
- [x] load-more 실패는 기존 목록 아래에 안내와 retry action을 표시한다.

## 5. Architecture Notes
- [x] cursor는 client/presentation의 opaque string이며 해석하지 않는다.
- [x] React는 transport를 직접 호출하지 않고 callback/state만 사용한다.
- [x] storage pagination 규칙을 UI에 재구현하지 않는다.
- [x] stale response guard는 desktop controller/entry 경계에 둔다.

## 6. Configuration Rules
- [x] page size 50은 현재 product policy의 immutable default로 전달한다.
- [x] 환경 변수와 외부 설정을 추가하지 않는다.
- [x] runtime 중 page policy를 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 정상 page query와 UI click 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] request/cursor behavior는 test double/source contract assertion으로 검증한다.

## 8. State Machine Requirements
- [x] history 상태에 `LoadingMore`와 `Empty`를 명시한다.
- [x] 부분 실패는 `loadMoreErrorCode`로 기존 Ready 목록과 구분하며 initial Failed와 혼동하지 않는다.
- [x] boolean loading flag 조합을 추가하지 않는다.

## 9. TDD Plan
- [x] revisionNumber label과 legacy fallback 실패 테스트를 먼저 작성한다.
- [x] load-more action/LoadingMore/부분 실패 render 실패 테스트를 먼저 작성한다.
- [x] entry cursor/limit/stale guard/merge source 계약 실패 테스트를 먼저 작성한다.
- [x] 최소 state/callback/presenter 구현 후 focused와 geometry 회귀를 실행한다.

## 10. Implementation Checklist
- [x] presenter/workbench/entry 테스트를 먼저 수정하고 RED를 확인한다.
- [x] state contract와 presenter label을 구현한다.
- [x] initial/load-more entry callback과 dedup merge를 구현한다.
- [x] catalog 문구, UI action, action manifest와 CSS를 구현한다.
- [x] Node focused tests, asset build, geometry, diff check를 실행한다.

## 11. Validation Checklist
- [x] nextCursor가 initial response에서 보존된다.
- [x] load-more가 cursor와 limit 50을 전송한다.
- [x] 기존 목록이 유지되고 중복 entry가 생기지 않는다.
- [x] stale document/generation/cursor response가 폐기된다.
- [x] load-more 실패 후 retry가 가능하다.
- [x] cursor와 version token이 visible/aria surface에 없다.

## 12. Completion Report
- [x] 변경 파일과 pagination 상태를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 남은 virtualization/version-pair/background diff 범위를 기록한다.

### Verified Result

- 구현: `revisionNumber` 기반 표시, 50개 초기 조회, opaque cursor 누적/중복 제거, generation-document-cursor stale guard, 부분 실패 재시도 UI를 연결했다.
- 변경: `document_history_presenter.ts`, `desktop_entry.ts`, `react_document_authoring_workbench.ts`, `ko_kr_catalog.ts`, `core_ui_action_manifest.ts`, `styles.css`와 관련 테스트를 수정했다.
- RED: focused 19개 중 4개 실패를 확인했다.
- GREEN: focused 19/19 통과, desktop asset build 통과, action geometry 35 runs/134 actions/0 gaps, `git diff --check` 통과.
- 남은 범위: 과거 두 버전 비교 선택 UI, 100개 초과 virtualization, background diff operation UI와 복원 상태 분리가 남아 있다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 version-version compare selection 또는 background diff 중 우선순위를 평가한다.
- [x] 실제 결과를 기준으로 다음 태스크를 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] cursor가 opaque하게 왕복되지 않는다.
- [ ] 상태 분리 없이 기존 restore 흐름과 안전하게 결합할 수 없다.
- [ ] 테스트/브라우저 환경이 없다.
- [ ] AGENTS와 충돌한다.

