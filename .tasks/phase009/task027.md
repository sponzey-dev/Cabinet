# 작업 027: Desktop asset FTS5 projection worker
Status: Completed

## 목표와 범위
- [x] macOS desktop의 durable asset search work를 selected FTS5 projection worker로 처리한다.
- [x] asset import 또는 lifecycle work가 metadata full scan 없이 desktop asset search에 반영됨을 regression으로 고정한다.
- 제외: network listener, shared deployment, permission UI redesign.

## 방법 선택
- 현재 순간: desktop asset search reader is FTS5-backed, but the desktop composition does not run the durable asset projection work queue.
- 대상 언어·실행 단위: Rust Tauri desktop projection composition and focused asset search regression.
- 지배적 위험: import metadata가 queue에 남아 FTS5 reader에는 보이지 않거나 document projection worker와 다른 index file을 쓰는 것.
- 선택한 방법론·패턴: TDD, existing asset worker usecase, selected FTS5 composition root.
- 검증 근거·종료 기준: queued durable asset work is processed into `search-projection.sqlite` and searched without catalog enumeration.

## 검증
- [x] RED: pre-worker desktop composition had no asset work queue consumer; FTS5 reader required test-only seeding.
- [x] GREEN: import enqueues durable work and desktop projection processes it into the selected FTS5 file.
- [x] REFACTOR: document and asset queues retain separate worker contracts and share only the selected adapter.
- [x] DOCS: desktop source index records producer/worker boundary.
- [x] REVIEW: focused import-to-search regression passes with no catalog enumeration in the search command.

## 결과
- 변경: import handoff, durable asset queue, and desktop selected FTS5 worker composition.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test asset_import_operation_runtime_tests --test projection_runtime_tests --test document_assets_runtime_tests --test document_search_runtime_tests --test v2_knowledge_search_runtime_tests` -> PASS (23)
- 문서: `apps/desktop/src-tauri/src/source.md` synchronized.
- 위험/다음: asset lifecycle delete/tombstone must be verified through the same desktop worker path.
