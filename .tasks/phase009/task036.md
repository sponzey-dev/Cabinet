# 작업 036: P1 asset search-projection batch tombstone correctness
Status: Completed

## 목표와 범위
- [x] batch asset-projection update가 archived/missing asset의 selected FTS5 projection과 resource reference를 제거하는지 TDD로 검증·수정한다.
- 제외: asset lifecycle UX 변경, package distribution, search ranking 정책 변경.

## 방법 선택
- 현재 순간: asset batch upsert는 inactive record를 건너뛰어 이전 projection이 남을 수 있다.
- 대상 언어·실행 단위: `Fts5SearchIndex` infrastructure adapter와 focused Rust tests.
- 지배적 위험: archived asset가 search 또는 resource reference로 계속 노출되는 current-only contract 위반.
- 선택한 방법론·패턴: RED fixture writes active asset then archived record; GREEN deletes by durable asset locator in the same transaction; preserve public ports.
- 검증 근거·종료 기준: focused adapter tests prove query and resource resolution no longer expose tombstoned assets, regression and formatting pass.

## 검증
- [x] RED: active asset followed by archived batch record left the asset searchable; focused test failed before the correction.
- [x] GREEN: every batch record first removes its locator-backed FTS row/key; archived or missing records also delete the opaque asset resource map in the same transaction.
- [x] REFACTOR: uses the same durable locator deletion pattern as active replacement and does not scan virtual FTS records.
- [x] DOCS: `crates/cabinet-platform/src/source.md`, task/state updated.
- [x] REVIEW: document projection paths and active asset behavior remain unchanged; engine types stay inside the platform adapter.

## 결과
- 변경: batch asset projection now tombstones inactive asset projection and opaque resource mapping atomically.
- 테스트: RED focused test failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (17); `git diff --check` on task036 paths -> PASS.
- 문서: platform source index and task/state updated.
- 위험/다음: full workspace and current macOS package gates remain unproven; project license declaration requires owner decision before external distribution.
