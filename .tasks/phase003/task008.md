# Task 008. 검색 결과 문서 왕복 컨텍스트 복원

## 1. Task Purpose
- [x] Search 결과에서 문서를 연 뒤 query, 선택 결과와 scroll 위치를 복원한다.
- [x] `plan.md`의 `NAV-007`, `NAV-009`, `SEARCH-011`을 구현한다.
- [x] 완료 후 문서 화면에서 명시적으로 검색 결과로 돌아갈 수 있어야 한다.

## 2. Current Context
- [x] Task 007은 빈 submit과 focus shortcut을 분리했다.
- [x] 현재 Search -> Document 전이는 navigator model은 메모리에 남기지만 복귀 action과 위치 복원 계약이 없다.
- [x] context는 사용자 query/화면 위치만 보유하고 path/version identity를 포함하지 않아야 한다.

## 3. Scope
### Included
- [x] `Results -> DocumentOpen -> Results` 검색 return context 상태를 구현한다.
- [x] Search main scroll과 result index를 안전한 숫자 DTO로 캡처/복원한다.
- [x] Document topbar에 조건부 “검색 결과로 돌아가기” action을 연결한다.
### Excluded
- [x] 브라우저 history API와 영구 저장은 제외한다.
- [x] pagination cursor와 검색 성능 개선은 후속 범위다.
- [x] native search/index 구현은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] query 시작, viewport capture, result open, return과 clear event를 순수 전이로 구현한다.
- [x] stale query나 invalid index/offset/document identity를 거부한다.
### Functional Unit 2
- [x] DOM adapter는 Search main scrollTop과 clicked result index만 읽는다.
- [x] 복원 시 bounded scroll을 적용하고 해당 결과 button에 focus한다.
### Functional Unit 3
- [x] desktop composition이 result open 전에 context를 캡처한다.
- [x] 조건부 return action이 Search route와 기존 navigator model을 복원한다.
- [x] 다른 경로로 연 문서에는 return action을 표시하지 않는다.

## 5. Architecture Notes
- [x] context transition은 React/DOM에 의존하지 않는다.
- [x] DOM 읽기/쓰기는 desktop UI adapter helper에 둔다.
- [x] route/native query는 기존 composition/port를 유지한다.
- [x] 내부 identity를 UI text와 로그에 노출하지 않는다.

## 6. Configuration Rules
- [x] 외부 설정과 환경 조회를 추가하지 않는다.
- [x] context는 component state로 명시적으로 보유한다.
- [x] runtime 중간 설정 변경을 하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 새 Product Log를 추가하지 않고 query를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 테스트 assertion만 사용한다.

## 8. State Machine Requirements
- [x] `Inactive | Results | DocumentOpen` 상태를 사용한다.
- [x] `SearchStarted`, `ViewportCaptured`, `ResultOpened`, `ReturnRequested`, `Cleared` event를 정의한다.
- [x] 잘못된 상태의 event는 기존 상태를 결정적으로 유지한다.

## 9. TDD Plan
- [x] 정상 왕복, stale query, invalid geometry RED test를 먼저 작성한다.
- [x] DOM capture/restore fake test를 먼저 작성한다.
- [x] 조건부 React action render test를 먼저 작성한다.
- [x] 최소 상태/adapter/composition 구현 후 전체 desktop tests를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인한다. 최초 실행은 module 부재, 이후 조건부 action 부재로 실패했다.
- [x] 검색 context transition을 구현한다.
- [x] viewport adapter를 구현한다.
- [x] authoring return action과 action manifest를 연결한다.
- [x] desktop entry capture/return/focus를 연결한다.
- [x] 관련 및 전체 tests/build를 실행한다.

## 11. Validation Checklist
- [x] query, selected index와 scroll이 복원된다.
- [x] 다른 경로의 문서에는 return action이 없다.
- [x] query 원문과 내부 identity가 로그/UI에 추가되지 않는다.
- [x] Domain/Usecase는 변경되지 않는다.
- [x] 테스트가 통과한다.

## 12. Completion Report
- [x] `desktop_search_return_context.ts`와 단위 테스트를 추가하고 authoring workbench, entry composition, CSS와 action manifest를 연결했다.
- [x] focused 53/53, desktop 전체 454/454를 통과했고 `node scripts/build_desktop_assets.mjs`가 완료됐다. 존재하지 않는 workspace build script 호출 실패는 저장소의 실제 빌드 명령으로 교정했다.
- [x] Phase 1에는 빠른 route 전환 stale 응답 차단과 Search 상태/pagination 표현이 남았다.

## 13. Next Task Decision Hook
- [x] Phase 1은 아직 완료되지 않았다.
- [x] 다음 우선순위로 20회 빠른 route 전환의 stale 응답 차단을 선택한다.
- [x] 다음 태스크를 route lifecycle, stale completion, deterministic validation의 3개 기능으로 제한한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 사용자 결정 또는 외부 권한이 필요하다.
- [ ] 테스트 환경으로 검증할 수 없다.
