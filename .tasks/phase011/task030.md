# 작업 030: V2 Recent Resource-kind Contract
Status: Completed

## 목표와 범위
- [x] recent-change public safe model이 document와 asset metadata resource kind를 명시한다.
- [x] FTS5 recent adapter가 candidate origin에서 kind를 보존함을 contract test로 고정한다.
- [x] 기존 v1 DTO와 cursor encoding을 변경하지 않는다.
- 제외: v2 URI presentation, REST route, stdio MCP process, listener/runtime composition.

## 방법 선택
- 현재 순간: v2 URI codec은 typed document/asset input을 요구하지만 `KnowledgeRecentChange`는 resource handle과 change kind만 보유해 kind를 안전하게 복원할 수 없다.
- 대상 언어·실행 단위: ports public-safe value object와 platform FTS5 recent adapter.
- 지배적 위험: `AssetAttached`/`AssetDetached` 외의 change kind로 resource 종류를 유추하거나 mapper가 임의 URI를 만드는 것.
- 선택한 방법론·패턴: additive bounded source-kind value carried from candidate discovery through the common port output; presentation mapping은 다음 task로 분리.
- 검증 근거·종료 기준: document and asset recent fixtures expose exact source kind, stale/cursor behavior remains unchanged, and no raw ID/path/history field becomes representable.

## 검증
- [x] RED: current recent model cannot assert resource kind for a document/asset mixed page.
- [x] GREEN: typed kind flows through FTS5 candidates and port output.
- [x] REFACTOR: only safe enum/value accessors; no protocol or storage type in ports.
- [x] DOCS: ports/platform source indices record the explicit origin contract.
- [x] REVIEW: no kind inference from change names, no v1 mutation, no listener.

## 결과
- 변경: `KnowledgeRecentChangeSourceKind::{Document, AssetMetadata}`를 common port에 추가하고 FTS5 document/asset candidate가 정확한 kind를 page item에 보존한다.
- 테스트: `cargo test -p cabinet-platform --features p1-fts5 --test fts5_knowledge_recent_changes_tests --locked --offline` -> PASS (3); `cargo test -p cabinet-usecases --test list_recent_knowledge_changes_tests --locked --offline` -> PASS (3); `cargo test -p cabinet-adapters --test mcp_knowledge_output_mapper_tests --locked --offline` -> PASS (5).
- 문서: ports와 platform source indices updated.
- 위험/다음: task031에서 이 explicit kind만 사용해 v2 public URI를 asset/recent output mapper에 적용하고 common semantic fixture를 만든다.
