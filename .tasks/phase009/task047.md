# 작업 047: P1 desktop selected-index corruption recovery audit
Status: Completed

## 목표와 범위
- [x] actual `DesktopProjectionRuntime`이 손상된 selected FTS5 SQLite projection에서 시작할 때의 fail-closed/recovery 동작을 재현한다.
- [x] release-smoke fixture recovery와 desktop composition recovery를 구분해 P1 후속 구현 범위를 확정한다.
- 제외: canonical data migration, automatic repair implementation, package release claim.

## 방법 선택
- 현재 순간: release smoke rebuilds a selected FTS5 fixture, but desktop runtime opens `search-projection.sqlite` directly and may surface only an unavailable error.
- 대상 언어·실행 단위: desktop projection runtime integration test and selected FTS5 durable file.
- 지배적 위험: fixture-only repair is mistaken for actual desktop recovery, or corrupt projection returns partial search data.
- 선택한 방법론·패턴: characterization RED writes invalid SQLite bytes before desktop runtime creation; capture only stable sanitized response and canonical-data preservation facts.
- 검증 근거·종료 기준: exact desktop result is recorded and next implementation requirement separates clean rebuild from query exposure.

## 검증
- [x] RED: initial corrupt-file assertion could not use `unwrap_err` because successful runtime type intentionally has no debug representation; corrected test records only stable error result.
- [x] GREEN: corrupt `search-projection.sqlite` causes `DesktopProjectionRuntime::new` to return `PROJECTION_SEARCH_INDEX_UNAVAILABLE`; no runtime is created and no partial query can execute.
- [x] REFACTOR: Not required: characterization only.
- [x] DOCS: Not required: no public/runtime behavior changed; task/state distinguishes fixture rebuild from desktop recovery.
- [x] REVIEW: fixture uses private bytes only in test input; asserted response is stable and sanitized. Existing release smoke remains separate evidence.

## 결과
- 변경: adds actual desktop selected-FTS corruption fail-closed characterization.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test projection_runtime_tests desktop_projection_runtime_fails_closed_when_selected_fts5_file_is_corrupt` -> PASS (1); target `git diff --check` -> PASS.
- 문서: task/state only.
- 위험/다음: automatic selected-index recovery is absent from desktop composition. A future repair must rebuild from canonical current data/work without returning empty or partial search as healthy.
