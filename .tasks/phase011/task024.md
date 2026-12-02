# 작업 024: Phase 1 Public Knowledge Contract Inventory
Status: Completed

## 목표와 범위
- [x] existing v1/v2 public knowledge DTO, REST mapper, MCP mapper와 fixture coverage를 inventory한다.
- [x] Phase 1 first contract gap을 implementation-sized task로 고정한다.
- 제외: listener/socket implementation, credential lifecycle UI, write endpoints

## 방법 선택
- 현재 순간: Phase 0 baseline gates and documentation status are complete; Phase 1 begins with v1 golden and v2 REST/MCP-neutral semantic output contracts.
- 대상 언어·실행 단위: core/adapter/platform public knowledge contract tests and mapper fixtures
- 지배적 위험: REST와 MCP의 output semantics를 independent fixtures로 drift시키거나 locator/write field를 public DTO에 노출하는 것
- 선택한 방법론·패턴: read-only inventory of existing source/contract tests, compare against Phase 1 acceptance criteria, then isolate one RED/GREEN task
- 검증 근거·종료 기준: current reusable fixture seams, missing assertions, and the smallest contract task are documented without feature code changes.

## 검증
- [x] REVIEW: v1 mapper/MCP output are safe but v1-only; v2 core/OpenAPI and desktop runtime cover asset/recent separately
- [x] PLAN: task025 adds v2 MCP-neutral asset/recent output mapping and source-derived semantic fixture tests

## 결과
- 변경: 없음 — public contract inventory only
- 확인: v1 search/current/related has mapper snapshots; v2 catalog/OpenAPI and desktop asset/recent runtime exist; `McpKnowledgeOutputMapper` lacks v2 asset/recent output types and shared tests
- 문서: no source responsibility changed
- 위험/다음: task025 must preserve v1 output and add no listener, write parameter, locator, internal ID or raw cursor state.
