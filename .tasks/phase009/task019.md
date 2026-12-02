# 작업 019: FTS5 production composition
Status: Completed

## 목표와 범위
- [x] macOS local desktop runtime의 selected search composition을 FTS5 durable projection으로 연결한다.
- [x] clean app data initialization과 current-only search smoke를 focused test로 고정한다.
- 제외: public DTO, remote service, Tantivy production dependency.

## 방법 선택
- 현재 순간: FTS5가 기본 `p1-fts5` feature로 선택되었고 release smoke가 durable SQLite projection을 연다.
- 대상 언어·실행 단위: Rust platform desktop composition and smoke tests.
- 지배적 위험: candidate-only feature or legacy index remains on production search path.
- 선택한 방법론·패턴: TDD, composition-root wiring, current-only durable projection.
- 검증 근거·종료 기준: fresh local root initializes FTS5 and search reads its projection without legacy scan.

## 검증
- [x] RED: durable reopen test initially rejected an invalid document-body fixture.
- [x] GREEN: default FTS5 feature, durable local construction, MVP and startup-repair smoke pass without the legacy index.
- [x] REFACTOR: shared SQLite schema initialization, candidate-only feature guards, source/state sync.
- [x] DOCS: `crates/cabinet-platform/src/source.md` records default FTS5 composition and recovery ownership.
- [x] REVIEW: targeted diff/check found no legacy search index on the release-smoke path or formatting errors.

## 결과
- 변경: `p1-fts5` default feature; release smoke opens `search-index/projection.sqlite`; candidate evidence remains `p1-candidates` only.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests --test mvp_end_to_end_smoke --test startup_repair_smoke` -> PASS (14); candidate evidence regression -> PASS (5).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: selected adapter exists; the next task must connect durable document projection work to it and prove current-only mutation/recovery readback.
