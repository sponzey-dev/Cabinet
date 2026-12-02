# 작업 006: CodeMirror 원문 편집 modal과 Markdown 왕복
Status: Completed

## 목표와 범위
- [x] 문서 편집기의 명시적 `원문 편집` action과 code/blockquote/callout/raw HTML source fallback이 같은 CodeMirror modal을 연다.
- [x] 적용만 canonical Markdown 저장 경로로 전체 source를 전달하고 취소/Escape는 본문을 변경하지 않는다.
- 제외: WYSIWYG 재설계, Markdown parser 전면 교체, diff/restore 변경.

## 방법 선택
- 현재 순간: current save/title/restart 계약은 task005에서 확인. CodeMirror mount adapter와 source session helper는 있지만 workbench 진입·적용·취소가 없고 syntax fallback callback은 no-op다.
- 대상 언어·실행 단위: React/TypeScript desktop presentation boundary 및 기존 authoring controller callback.
- 지배적 위험: modal draft가 취소 시 canonical body를 오염시키거나 적용 시 unsupported Markdown을 정규화해 손실시킬 수 있다.
- 선택한 방법론·패턴: TDD로 기본 화면 진입 및 modal 계약을 실패시킨 뒤, CodeMirror draft를 격리하고 적용 때만 `onBodyChange`를 호출한다. 기존 safe dialog/keyboard/accessibility 패턴을 따른다.
- 검증 근거·종료 기준: React surface/workbench, CodeMirror adapter, Markdown source-session tests 통과; 저장 callback은 apply 때만 1회 호출되고 cancel은 0회다.

## 검증
- [x] RED: 기본 화면에서 source action 없음과 code/blockquote fallback 누락을 재현했다.
- [x] GREEN: isolated CodeMirror draft·apply/cancel, exact source round-trip 및 unsafe placeholder/action을 구현했다.
- [x] REFACTOR: CodeMirror는 desktop React boundary에만 두고 기존 authoring callback/Crepe presentation adapter를 재사용했다.
- [x] DOCS: desktop source indexes, `PROJECT.md` REQ-02, README, ROADMAP, SCHEDULE을 동기화했다.
- [x] REVIEW: focused editor/fallback suites 101/101 PASS; desktop entry esbuild PASS; `git diff --check` PASS.

## 결과
- 변경: CodeMirror source-edit toolbar/modal, explicit apply/cancel draft lifecycle, safe fallback action for code/blockquote/callout/raw HTML, parser-backed fallback ranges, reused editor synchronization on current-body change.
- 테스트: `desktop_milkdown_cabinet_syntax_contract_tests.ts`, `desktop_milkdown_adapter_cabinet_composition_tests.ts`, `desktop_milkdown_cabinet_plugin_bridge_tests.ts`, `react_milkdown_document_surface_tests.ts`, `desktop_react_authoring_workbench_tests.ts`, `milkdown_markdown_roundtrip_tests.ts`, `desktop_codemirror_adapter_contract_tests.ts`, `codemirror_action_identity_tests.ts`, `desktop_milkdown_runtime_mount_tests.ts`, `desktop_editor_surface_boundary_tests.ts` — 101/101 PASS.
- 문서: `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`, `PROJECT.md` REQ-02, `README.md`, `ROADMAP.md`, `SCHEDULE.md`.
- 위험/다음: broader WYSIWYG/source round-trip and unsupported link/asset edge cases remain; task007 begins Markdown diff determinism. No new package receipt or human macOS UI certification.
