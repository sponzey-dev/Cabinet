# 작업 002: 문서 작성과 공통 진입 현재 source 검증
Status: Completed

## 목표와 범위
- [x] canonical Markdown source가 저장·재오픈·재시작 후 동일하게 유지되고, raw modal apply/cancel이 이를 손상시키지 않는다.
- [x] Document resume와 root-owned recent shortcuts가 명시적 Search route 및 문서 제목과 일치한다.
- 포함: REQ-02/03의 실제 authoring·route 계약. Unsupported Markdown은 원문을 보존하고 안전한 `원문에서 편집` 경로를 제공한다.
- 제외: 시각 redesign, diff/restore/delete(Phase 3), package receipt, 실제 사용자 자료/Keychain, 다른 컴퓨터/human GUI.

## 방법 선택
- 현재 순간: current worktree에 Milkdown/CodeMirror surface, route/menu shortcut과 Tauri authoring changes가 있다. Source indexes는 TS presentation/modal와 Rust durable authoring/query/navigation suites를 소유한다. Archive는 test results를 기록하지만 current source acceptance로 다시 실행하지 않았다.
- 대상 언어·실행 단위: TypeScript desktop editor/workbench/controller contracts; Rust Tauri `document_authoring_runtime_tests`, `document_query_runtime_tests`, `document_navigator_runtime_tests`; synthetic Markdown/profile.
- 지배적 위험: editor surface/raw modal이 canonical Markdown을 변형하거나 Document route와 Home/Search의 document identity·title·recent list가 분기하는 것.
- 선택한 방법론·패턴: source/test index를 먼저 확인하고 existing regressions를 current source에서 실행한다. 누락된 동작이 재현되면 정확한 failing test를 먼저 추가한 뒤 최소 boundary fix를 한다.
- 검증 근거·종료 기준: Markdown roundtrip/fallback/modal lifecycle, save/reopen durable readback, active Document resume와 recent/Search separation이 관련 TS/Rust suites에서 통과하고 source indexes/PROJECT REQ-02/03이 일치한다.

## 검증
- [x] BASELINE: editor/modal/menu/route implementations and owning TS/Tauri test indexes and assertions directly checked; no feature failure exposed.
- [x] GREEN: desktop TypeScript focused suites 108/108 and Tauri authoring/query/navigator/cross-surface restart suites 26/26 passed on the current source.
- [x] REFACTOR: Not required; no behavior change or independent cleanup was made in this task.
- [x] DOCS: `PROJECT.md` REQ-02/03, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, and `.tasks/plan.md` reflect Phase 1/2 current-source status. Existing desktop and Tauri test indexes already match their owners; `MVP_RELEASE.md` remains unchanged because no artifact receipt was produced.
- [x] REVIEW: direct source/test review found no editor/domain leakage, raw source or IDs exposed in surrounding UI, or route/Search alias; repository whitespace review passed.

## 결과
- 변경: No production code change was needed; current-source implementation already met this task’s tested contract.
- 테스트: desktop TS 108/108; Tauri authoring 18/18, navigator 3/3, query 4/4, cross-surface restart 1/1; all passed.
- 문서: Primary requirement/current-state/schedule records and active phase status synchronized. No package receipt added.
- 위험/다음: Packaged app/human UI evidence remains separate from this source-level task; continue Phase 3 with history/diff current-source verification.
