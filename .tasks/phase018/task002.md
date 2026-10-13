# 작업 002: canonical 문서 저장과 제목 readback
Status: Completed

## 목표와 범위
- [x] create/update가 전체 canonical Markdown body를 current revision으로 보존하고 제목을 첫 물리적 줄에서 파생한다.
- [x] 별도 runtime 재시작 뒤 current read가 같은 version, body, title을 반환한다.
- 제외: editor modal 편집/취소는 task001, route/recent shortcuts는 후속 task다.

## 방법 선택
- 현재 순간: Tauri runtime test는 create→current read→update→restart readback을 직접 확인하고 DTO query mapper에서 title을 Markdown body로부터 파생한다. 이를 current source에서 검증한다.
- 대상 언어·실행 단위: Rust integration test 및 TypeScript desktop presenter boundary.
- 지배적 위험: current pointer와 durable canonical body/title이 저장·재시작 사이에 다른 revision을 가리킬 수 있다.
- 선택한 방법론·패턴: existing runtime test를 `--exact`로 실행하는 characterization baseline; gap이 있으면 stale/partial readback regression을 먼저 RED로 추가한다.
- 검증 근거·종료 기준: `document_authoring_runtime_tests::durable_authoring_runtime_creates_reopens_updates_and_survives_restart`와 derived-title workbench presentation test가 통과하고 current version/body/title이 create, update, reopen에서 일치한다.

## 검증
- [x] BASELINE: runtime revision mapper와 create→current→update→restart test를 직접 확인; exact Rust test 1/1 PASS, desktop authoring presenter suite 51/51 PASS.
- [x] GREEN: production gap 없음. 기존 runtime 경로의 current version/body/title이 create·update·별도 runtime reopen에서 일치한다.
- [x] REFACTOR: `Not required: source 구조와 동작 변경 없음`.
- [x] DOCS: `Not required: 기존 source index가 runtime/presenter 경계를 정확히 설명하고 public 동작은 변하지 않음`.
- [x] REVIEW: source/test 경계와 current/history projection을 확인하고 `git diff --check` PASS; 기존 unrelated diff 보존.

## 결과
- 변경: Production 변경 없음; 확인된 current-source 저장·제목·재시작 계약을 증거로 닫음.
- 테스트: exact Rust runtime 1/1 PASS; desktop authoring TypeScript 51/51 PASS.
- 문서: 추가 동기화 불필요; Phase 1 인수 후 PROJECT 요구 상태 갱신.
- 위험/다음: route/recent ownership과 Document resume/Search 진입을 task003에서 검증.
