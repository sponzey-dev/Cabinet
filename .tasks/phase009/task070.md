# 작업 070: selected FTS5 recovery composition regression
Status: Completed

## 목표와 범위
- [x] selected FTS5 desktop runtime이 clean/corrupt projection에서 canonical current data로 recovery되는 것을 재검증한다.
- [x] desktop production runtime에 deferred Tantivy dependency가 없음을 검증한다.
- 제외: recovery algorithm 변경, package signing/notarization, shared server.

## 방법 선택
- 현재 순간: task069 selected FTS5; desktop runtime owns `open_or_recover` and existing tests cover corruption/recovery-required paths.
- 대상 언어·실행 단위: Tauri desktop projection runtime integration tests and locked dependency tree.
- 지배적 위험: empty/openable projection is exposed as healthy after corruption, or benchmark-only Tantivy reaches runtime composition.
- 선택한 방법론·패턴: characterization regression against clean and corrupt index cases; dependency-tree negative assertion.
- 검증 근거·종료 기준: focused runtime suite passes and desktop tree contains no Tantivy package.

## 검증
- [x] RED: previous evidence was selection-independent and needed current selected-engine confirmation.
- [x] GREEN: nine focused clean/corrupt/recovery-required runtime tests pass; desktop tree has no Tantivy package.
- [x] REFACTOR: not applicable.
- [x] DOCS: no public contract changed; task/state evidence updated.
- [x] REVIEW: test fixtures retain all app data and corrupt bytes locally.

## 결과
- 변경: no production code change.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test projection_runtime_tests` -> PASS (9); desktop tree Tantivy absence -> PASS.
- 문서: Not required: public contract unchanged.
- 위험/다음: current package/full-workspace release evidence.
