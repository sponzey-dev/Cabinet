# 작업 026: Public Related-Knowledge Result Schema
Status: Completed

## 목표와 범위
- [x] REST v1와 MCP related result가 opaque resource, title, relation kind, source revision만 노출하는 bounded schema를 공유한다.
- [x] raw path, internal ID, version pointer, storage locator와 graph rendering data를 result에 포함하지 않는다.
- 제외: listener, pagination extension, graph UI와 write API.

## 방법 선택
- 현재 순간: related input and permission contracts exist but no external safe result mapper exposes the authorized current relation projection.
- 대상 언어·실행 단위: Rust core schema catalog, adapter/server result mappers and snapshots.
- 지배적 위험: related output introduces a second public representation with unsafe fields or diverges between REST and MCP.
- 선택한 방법론·패턴: TDD, immutable catalog plus protocol-specific mapping of common safe DTOs.
- 검증 근거·종료 기준: identical field snapshot, opaque resource round-trip and no raw locator field.

## 검증
- [x] RED: no related result schema or mapper exists.
- [x] GREEN: focused catalog/REST/MCP output tests pass.
- [x] REFACTOR: catalog remains transport-neutral; serializers/listeners stay outside.
- [x] DOCS: source indexes and task state synchronized.
- [x] REVIEW: no sensitive logging, listener or graph rendering scope added.

## 결과
- 변경: v1 catalog와 REST/MCP mapper에 current relation의 opaque resource, title, relation kind, source revision schema를 추가했다.
- 테스트: `cargo test -p cabinet-core --test public_knowledge_schema_tests --locked --offline`, `cargo test -p cabinet-adapters --test mcp_knowledge_output_mapper_tests --locked --offline`, `cargo test -p cabinet-server --test v1_related_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: core, adapters, server source index 동기화 완료.
- 위험/다음: related pagination과 OpenAPI declaration contract는 아직 남았고 listener는 범위 밖이다.
