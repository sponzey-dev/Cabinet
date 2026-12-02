# 작업 002: Current Asset Metadata Read Boundary
Status: Completed

## 목표와 범위
- [x] opaque asset resource로 current safe metadata를 조회하는 port/usecase를 만든다.
- [x] Read scope, stale/missing/corrupt failure와 raw locator/binary 비노출을 계약으로 고정한다.
- 제외: REST/MCP mapper, asset binary, recent changes, rate/audit runtime

## 방법 선택
- 현재 순간: selected FTS5는 asset resource를 resolve하지만 document-only `KnowledgeReadPort`는 asset metadata를 거부한다.
- 대상 언어·실행 단위: Rust ports/usecases와 selected local adapter
- 지배적 위험: asset metadata를 document Markdown 경계로 우회하거나 path/asset ID/binary를 public DTO에 넣는 것
- 선택한 방법론·패턴: TDD port/usecase fake → selected adapter current lookup → safe DTO mapper seam
- 검증 근거·종료 기준: Read scope와 missing/stale/corrupt fail-closed, metadata-only output을 unit/adapter tests가 증명한다.

## 검증
- [x] RED: asset read contract/usecase와 selected adapter failure test
- [x] GREEN: port, usecase, minimal selected adapter implementation
- [x] REFACTOR: shared opaque-resource validation과 error mapping 정리 후 집중 회귀
- [x] DOCS: 적용 source.md와 public declaration 문서 갱신
- [x] REVIEW: document-only read separation, raw locator/binary/log 비노출 확인

## 결과
- 변경: `KnowledgeAssetMetadataPort`, `ReadCurrentAssetMetadata`, selected FTS5 adapter
- 테스트: `cargo test -p cabinet-usecases --test read_current_asset_metadata_tests --locked --offline` -> PASS (3); `cargo test -p cabinet-platform --test fts5_knowledge_asset_metadata_tests --locked --offline` -> PASS (2)
- 문서: ports/usecases/platform source index 갱신; 제품 문서는 실제 transport 제공 전이라 불필요
- 위험/다음: recent changes의 current-only authority를 Home DTO와 분리해 정의
