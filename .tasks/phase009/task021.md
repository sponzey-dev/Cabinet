# 작업 021: Durable asset work to FTS5 projection
Status: Completed

## 목표와 범위
- [x] durable asset search projection work를 selected FTS5 writer에 조립하는 platform runtime 경계를 만든다.
- [x] asset metadata upsert/archive/delete와 reopen readback을 focused integration test로 고정한다.
- 제외: asset public read contract, remote service, permission UI.

## 방법 선택
- 현재 순간: FTS5는 asset writer를 구현하고 usecase asset worker는 존재하지만 selected-engine composition helper가 없다.
- 대상 언어·실행 단위: Rust platform composition 및 FTS5 asset integration tests.
- 지배적 위험: canonical asset lifecycle 이후 durable work가 legacy/in-memory writer에만 반영되거나 재시작 뒤 stale asset이 검색되는 것.
- 선택한 방법론·패턴: TDD, typed existing asset work/recovery port 재사용, durable reopen readback.
- 검증 근거·종료 기준: canonical metadata record와 tombstone work가 FTS5 asset projection을 갱신하고 reopen 뒤 archive/delete가 노출되지 않는다.

## 검증
- [x] RED: selected FTS5 asset-work composition helper was absent.
- [x] GREEN: `run_fts5_asset_projection_worker` composes typed existing work with file-backed FTS5; upsert and archive tombstone survive reopen.
- [x] REFACTOR: reuses the typed asset worker and its policy/error mapping without lifecycle duplication.
- [x] DOCS: `crates/cabinet-platform/src/source.md` records the asset composition boundary.
- [x] REVIEW: targeted diff/check and FTS5 adapter regression pass; asset query remains engine indexed.

## 결과
- 변경: platform FTS5 asset projection composition helper; durable asset integration now runs through it and reopens SQLite after the archive tombstone.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (11).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: release/desktop search paths still require a single selected projection runtime rather than manual smoke upserts.
