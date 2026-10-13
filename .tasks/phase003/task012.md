# Task 012. 삭제된 마지막 문서 Target Fallback

## 1. Task Purpose
- [x] 삭제된 마지막 작업 문서를 문서 메뉴가 다시 열지 않게 한다.
- [x] `DOC-001`~`DOC-003`, `HOME-002`, Phase 2 deleted-last 흐름에 기여한다.
- [x] current 후보에 마지막 문서가 없으면 최근 current 문서, 그것도 없으면 empty state로 전환한다.

## 2. Current Context
- [x] resolver는 마지막 ID가 non-empty이면 recent current projection과 대조하지 않고 우선 반환한다.
- [x] `resumeDocument`는 Home recent current projection을 이미 resolver에 전달한다.
- [x] resolver는 순수 UI navigation policy이며 repository I/O를 수행하지 않는다.

## 3. Scope
### Included
- [x] last ID가 current candidate 목록에 존재할 때만 LastDocument를 반환한다.
- [x] 삭제된 last ID는 첫 recent current document로 fallback한다.
- [x] 후보가 없으면 EmptyWorkspace를 유지한다.
### Excluded
- [x] 문서 삭제 command와 startup reconciliation 구현은 변경하지 않는다.
- [x] recent query limit과 정렬 정책은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] current candidate를 trim, deduplicate한 뒤 last membership을 검사한다.
- [x] 삭제·blank·duplicate fixture를 결정적으로 처리한다.
### Functional Unit 2
- [x] entry는 기존 recent current projection을 그대로 전달한다.
- [x] fallback은 기존 `openDocument`와 empty route를 사용한다.

## 5. Architecture Notes
- [x] pure resolver만 변경하며 React/native I/O를 추가하지 않는다.
- [x] visible UI에 identity/path를 추가하지 않는다.
- [x] current source는 Home usecase output을 유지한다.

## 6. Configuration Rules
- [x] 설정과 환경 값을 추가하지 않는다.

## 7. Logging Requirements
- [x] 정상 fallback에 새 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [x] `LastDocument | RecentDocument | EmptyWorkspace` 명시적 결과를 유지한다.
- [x] 삭제된 last는 LastDocument terminal로 갈 수 없다.

## 9. TDD Plan
- [x] deleted last, valid last, duplicate/blank current 후보 RED test를 먼저 작성한다.
- [x] 최소 resolver 변경 후 focused/전체 desktop test와 build를 실행한다.

## 10. Implementation Checklist
- [x] RED에서 삭제된 last가 `LastDocument`로 반환되는 결함을 확인했다.
- [x] membership/fallback을 구현한다.
- [x] entry integration을 재검증한다.
- [x] 전체 회귀를 실행한다.

## 11. Validation Checklist
- [x] 삭제된 last ID를 반환하지 않는다.
- [x] recent current가 있으면 첫 문서를 반환한다.
- [x] current 후보가 없으면 empty state다.
- [x] Search로 이동하는 fallback이 없다.

## 12. Completion Report
- [x] `desktop_document_menu_target.ts`와 deleted/duplicate fixture 테스트를 변경했다.
- [x] focused 17/17, 전체 desktop 469/469와 asset build를 통과했다. Phase 2에는 Home summary/current convergence 검증이 남았다.

## 13. Next Task Decision Hook
- [x] 추가 대조에서 `SEARCH-006` snippet 손실을 발견해 Phase 1을 다시 열고 이를 우선한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] current existence source 변경에 사용자 결정이 필요하다.
