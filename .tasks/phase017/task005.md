# 작업 005: Markdown 문서 current 저장·파생 제목·restart 계약
Status: Completed

## 목표와 범위
- Phase 2의 current Markdown save와 first-line derived title 동작을 current source 기준으로 대조한다.
- stale expected-version conflict가 write/revision/attachment mutation 없이 실패하는지 확인한다.
- 재시작 뒤 current body/title와 history authority가 일치하는지 검증한다.
- 제외: editor visual redesign, Milkdown/source-mode feature expansion, diff/restore (별도 task), Web/MCP/다른 플랫폼.

## 방법 선택
- 현재 근거: `PROJECT.md`는 Markdown을 canonical 저장형으로 두고, Milkdown을 presentation adapter, CodeMirror를 명시적 원문 modal로 제한한다. Phase 2 계획은 current/history 분리와 first-line title을 요구한다.
- 대상: desktop authoring controller, source modal/native DTO boundary, document revision usecase, current pointer/version store, integration tests.
- 위험: presentation state를 canonical body로 오해하거나 stale editor write가 current/history/attachment state를 부분 갱신할 수 있다.
- 방법: 문서 작성/수정 runtime tests와 usecase tests를 current tree에서 우선 실행해 contract gap을 찾고 최소 변화만 수행한다.

## 검증
- [x] RED/evidence gap: controller/usecase/native suites에서 canonical body/title, stale guard no-write, restart current/history readback을 대조했다.
- [x] GREEN/evidence: current document body/title와 restart readback이 canonical Markdown/current pointer를 따르고 stale update는 write 없이 거부된다.
- [x] REFACTOR: production 변경 불필요; `PROJECT.md`에는 editor presentation/fallback 검증을 남은 Phase 2 항목으로 구분했다.
- [x] DOCS: `PROJECT.md` REQ-02와 `apps/desktop/src-tauri/source.md` current evidence를 동기화했다.
- [x] REVIEW: 세 집중 명령 62/62 PASS; 문서/작업 상태를 갱신한 뒤 `git diff --check`도 PASS했다.

## 결과
- 변경: 테스트 assertion 보강; production 코드 변경 없음.
- 테스트: `create_document_revision_tests`, `update_document_revision_tests`, `guarded_authoring_tests` 13/13; `document_authoring_runtime_tests`, `document_mutation_runtime_tests` 27/27; desktop authoring controller/transport/entry 22/22.
- 문서: `PROJECT.md` REQ-02와 `apps/desktop/src-tauri/source.md`에 current read/title/restart 및 미검증 editor fallback 경계를 기록.
- 위험/다음: unsupported Markdown safe presentation과 `원문에서 편집` CodeMirror modal은 task006; diff/restore도 Phase 2 잔여 계약.
