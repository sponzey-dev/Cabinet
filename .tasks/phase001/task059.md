# Task 059. Document attachment panel and workflow wiring

## 1. Task Purpose
- [x] 사용자가 문서 화면을 떠나지 않고 파일을 추가하고 목록/상세/미리보기/연결 해제를 수행하게 한다.
- [x] plan Phase 6의 `DocumentInspector` attachment lifecycle을 실제 revisioned backend에 연결한다.
- [x] 완료 후 attachment mutation 성공은 문서 첨부 목록과 이력을 함께 갱신한다.

## 2. Current Context
- [x] product native import/link/unlink는 attachment revision을 만든다.
- [x] 작성 화면은 asset snapshot/callback을 받지 않고 attachment route로 이동하는 링크만 제공한다.
- [x] asset query effect는 Assets route에서만 실행된다.
- [x] history와 diff는 작성 화면에 이미 연결돼 있다.

## 3. Scope
### Included
- [x] 문서 전용 attachment panel presentation component를 추가한다.
- [x] Document route에서 현재 문서 asset snapshot을 load하고 actions를 주입한다.
- [x] import/unlink 성공 뒤 attachment list와 history를 invalidate/refetch한다.
### Excluded
- [x] 전체 inspector tab 전환과 information tab은 후속 UI 정리 태스크로 넘긴다.
- [x] OS 기본 앱 열기 command는 이 태스크에서 추가하지 않는다.
- [x] workspace asset library의 기존 레이아웃은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] Loading/Empty/Ready/Failed와 Selecting/Importing/Completed/Failed 상태를 한국어로 표시한다.
- [x] add/retry/cancel/select/preview/unlink/library actions에 stable `data-action`과 disabled 조건을 둔다.
- [x] raw ID, version token, storage path를 visible text로 렌더링하지 않는다.
### Functional Unit 2
- [x] 문서 route 진입/문서 변경 시 `list_document_assets`를 실행한다.
- [x] 선택 시 detail을 load하고 preview modal을 기존 safe presentation으로 표시한다.
- [x] unlink는 별도 `unlink-document-asset` command로 연결하고 asset object 삭제를 암시하지 않는다.
### Functional Unit 3
- [x] import/unlink 완료 후 history를 다시 읽어 attachment-only revision을 즉시 표시한다.
- [x] stale generation 결과는 기존 controller guard로 폐기한다.
- [x] asset route workflow 회귀를 유지한다.

## 5. Architecture Notes
- [x] React component는 presentation만 담당하고 filesystem/Tauri invoke를 직접 호출하지 않는다.
- [x] entry composition이 controller callbacks와 snapshot을 주입한다.
- [x] asset domain 규칙은 기존 usecase/runtime에 유지한다.
- [x] 내부 ID는 DOM action attribute에만 허용하고 visible text에는 금지한다.

## 6. Configuration Rules
- [x] 새 환경 변수/외부 설정을 추가하지 않는다.
- [x] picker와 asset clients는 startup composition에서 생성된 dependency를 재사용한다.
- [x] 동적 설정 변경을 만들지 않는다.

## 7. Logging Requirements
### Product Log
- [x] UI click 로그를 추가하지 않는다.
- [x] backend의 import/attachment revision 이벤트를 사용한다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 렌더/callback tests로 대체한다.

## 8. State Machine Requirements
- [x] 기존 asset surface/import/mutation/preview states를 그대로 사용한다.
- [x] UI boolean loading flag를 추가하지 않는다.
- [x] Failed/Cancelled/Completed presentation과 retry/cancel action을 테스트한다.

## 9. TDD Plan
- [x] Ready/Empty/Importing/preview 렌더 테스트를 먼저 작성한다.
- [x] 문서 route asset load와 callback contract test를 작성한다.
- [x] RED에서 기존 작성 화면에 첨부 파일명이 없음을 확인한 뒤 component와 entry wiring을 최소 구현한다.
- [x] authoring/asset/route tests와 desktop build를 실행한다.

## 10. Implementation Checklist
- [x] 실패 렌더 테스트를 먼저 작성한다.
- [x] document attachment panel component를 추가한다.
- [x] workbench options/callbacks에 asset contract를 추가한다.
- [x] entry query effect와 action wiring을 추가한다.
- [x] 성공 후 history refresh를 연결한다.
- [x] CSS responsive/overflow와 action geometry를 보강한다.
- [x] tests/build/diff check를 실행한다.

## 11. Validation Checklist
- [x] 문서 화면에서 첨부 목록과 파일 추가 action이 보인다.
- [x] 파일 선택/미리보기/닫기/연결 해제가 callback과 controller에 연결된다.
- [x] 내부 ID/token/path가 visible text에 없다.
- [x] mutation 후 첨부 목록과 history가 갱신된다.
- [x] presentation이 외부 framework 타입을 domain에 누출하지 않는다.
- [x] 설정과 로그 정책을 지킨다.

## 12. Completion Report
- [x] `react_document_attachment_panel.ts`를 추가하고 workbench/entry에 문서 범위 asset snapshot과 명령 callback을 주입했다.
- [x] import와 unlink 성공 시 첨부 목록 readback 뒤 작성 이력을 다시 조회하도록 연결했다.
- [x] 문서 첨부 액션 10개를 core UI action manifest에 분류하고 전체 literal action 분류 테스트를 추가했다.
- [x] RED: 작성 workbench 렌더 테스트 9개 중 1개가 `architecture.pdf` 부재로 실패했고, browser action geometry가 미등록 문서 첨부 액션 5개로 실패했다.
- [x] GREEN: authoring/route/asset/shell/CSS 관련 39개 테스트와 action manifest 관련 9개 테스트가 통과했다.
- [x] `node scripts/build_desktop_assets.mjs`와 `git diff --check`가 통과했다.
- [x] browser geometry는 35개 route/viewport run, 137개 action, gap 0으로 통과했다.
- [x] OS 기본 앱 열기는 기존 계획대로 후속 범위이며, 연결 해제 확인 dialog와 tabbed inspector는 Task 060에서 처리한다.

## 13. Next Task Decision Hook
- [x] plan 목표는 아직 미달성이다.
- [x] 현재 누적 세로 패널과 즉시 연결 해제 UX를 먼저 해결하기 위해 tabbed inspector 통합을 선택했다.
- [x] Task 060을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 사용자 결정이 필요한 destructive UX가 발생했다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] UI 검증 환경이 없다.
- [ ] AGENTS와 충돌한다.
