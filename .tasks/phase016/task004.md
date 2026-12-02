# 작업 004: 버전 비교와 deterministic line diff
Status: Completed

## 목표와 범위
- [x] current↔version 및 version↔version diff 입력 경계가 명시적이고, 줄 삽입·삭제 때문에 뒤의 동일 문장을 대량 변경으로 오인하지 않는다.
- [x] 빈 문서, 첫 줄 제목 변경, 긴 줄, 한글/Unicode와 동일 내용의 결과가 결정적이며 current/history authority를 혼동하지 않는다.
- 제외: restore preview/apply, 첨부 UI, performance benchmark, 전체 Markdown renderer, user app-data.

## 방법 선택
- 현재 순간: create/edit/save canonical body·title·recent readback과 unsupported syntax fallback의 targeted source/runtime tests가 통과했다. 다음 위험은 version pair가 잘못 지정되거나 line insertion이 diff의 나머지를 모두 변경으로 표시하는 것이다.
- 대상 언어·실행 단위: `cabinet-usecases` diff/query tests, desktop authoring runtime/query tests 및 관련 presenter/controller.
- 지배적 위험: snapshot/current 선택이 잘못되거나 line alignment 불안정으로 사용자에게 대량의 거짓 변경을 보이는 것.
- 선택한 방법론·패턴: TDD. 먼저 inserted-line regression과 명시적인 left/right source contract를 검사하고, 이미 pass라면 evidence-only로 task를 닫는다.
- 검증 근거·종료 기준: current↔specific-version과 version↔version의 query path가 분리되고, deterministic sequence diff에서 later identical lines remain unchanged across repeated runs.

## 검증
- [x] BASELINE: diff/query Rust, native runtime, desktop presentation/transport/controller targets all passed.
- [x] RED/contract assessment: middle insertion and current/version vs version/version contracts were already covered; no behavioral defect found. Added an explicit Unicode/grapheme/long-line deterministic fixture to close a direct evidence gap.
- [x] GREEN: the new test passes; production diff/query logic was not changed.
- [x] REFACTOR: Not required.
- [x] DOCS: no source responsibility/boundary change; result stored here.
- [x] REVIEW: repeated outputs match, one inserted line remains the only addition, later long/Unicode lines remain equal; no user data used.

## 결과
- 변경: added a regression fixture for repeated deterministic sequence diff with a long Japanese line, emoji, combining mark, Arabic text and a family ZWJ sequence. No production code changed.
- 테스트: `document_diff_tests` 10/10, `authoritative_document_diff_tests` 6/6, `compare_document_versions_tests` 7/7, `document_diff_query_executor_tests` 4/4, native `document_diff_runtime_tests` 8/8 and focused desktop diff UI/transport/controller 18/18 PASS.
- 문서: task evidence only; current plan already specifies the diff boundary and remains Phase 2 in progress.
- 위험/다음: restore preview/apply guard, conflict no-write semantics, append/history and projection readback remain; task005 starts the guarded success/conflict path.
