# 작업 001: Markdown source 편집 손실 방지
Status: Completed

## 목표와 범위
- [x] CodeMirror source modal의 적용은 완전한 Markdown source를 기존 authoring 저장 경로로 보내고, 취소/Escape는 canonical body에 영향을 주지 않는다.
- [x] 일반 surface에서 지원하지 않는 Markdown을 안전하게 다루고 사용자가 source modal에서 원문을 편집할 수 있다.
- 제외: 첫 줄 제목·durable save/reopen, route/recent shortcuts는 다음 Phase 1 task에서 검증한다.

## 방법 선택
- 현재 순간: desktop source index는 private-draft modal 및 safe fallback 계약을 가리킨다. 기존 파일은 변경된 worktree 상태이므로 실제 source/test를 확인하기 전 gap이나 완료를 추정하지 않는다.
- 대상 언어·실행 단위: TypeScript, `apps/desktop` editor presentation and authoring boundary.
- 지배적 위험: Milkdown parse/render 변환이나 modal 적용 경계에서 canonical Markdown이 조용히 손실·변형될 수 있다.
- 선택한 방법론·패턴: 기존 round-trip/fallback 테스트를 current source에서 먼저 실행하는 characterization baseline; 누락이면 최소 failing regression을 추가하는 TDD.
- 검증 근거·종료 기준: `react_milkdown_document_surface_tests.ts`, `desktop_react_authoring_workbench_tests.ts`, `desktop_milkdown_cabinet_syntax_contract_tests.ts`, `milkdown_markdown_roundtrip_tests.ts`가 적용·취소·fallback·source fidelity 계약을 통과하고, source/layer 경계를 확인한다.

## 검증
- [x] BASELINE: 관련 source와 four focused suites를 직접 확인; 기존 네 suite 79/79 PASS.
- [x] GREEN: production gap 없음. 실제 CodeMirror `Escape` bubbling→modal dismissal→draft discard→reopen-original 경로를 regression으로 추가; modal suite 10/10 및 전체 focused suites 79/79 PASS.
- [x] REFACTOR: `Not required: production behavior와 구조를 변경하지 않은 테스트 보강`.
- [x] DOCS: `apps/desktop/tests/source.md`가 source modal의 cancel/Escape draft discard coverage를 명시. Public behavior와 production ownership은 변하지 않아 PROJECT/README/MVP_RELEASE 갱신은 불필요.
- [x] REVIEW: 해당 테스트/index diff와 계층 경계 확인, `git diff --check` PASS; 이 task 밖의 기존 dirty diff는 보존.

## 결과
- 변경: Escape 취소 통합 회귀 1개와 desktop test source index 설명 추가. Production source 변경 없음.
- 테스트: 관련 TypeScript suites 79/79 PASS; modal suite 단독 재실행 10/10 PASS.
- 문서: desktop test `source.md` 완료; 제품 동작 문서는 동작 변경이 없어 갱신하지 않음.
- 위험/다음: Phase 1 저장/첫 줄 제목 durable readback 및 route/recent 계약을 별도 task에서 재검증.
