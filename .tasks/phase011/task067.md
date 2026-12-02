# 작업 067: MCP Resource Discovery Contract
Status: Completed

## 목표와 범위
- [x] MCP `resources/list`와 fixed document/asset resource template discovery를 bounded, non-enumerating contract로 제공한다.
- [x] discovery는 current documents/assets 전체를 스캔하거나 title/path/internal ID를 노출하지 않으며 list-change subscription을 광고하지 않는다.
- 제외: resource pagination/cursors, resource subscriptions/list-changed notifications, binary/download, audit/rate execution, desktop launcher.

## 방법 선택
- 현재 순간: typed document/asset `resources/read` exists, but capability advertises resources without list/template dispatch.
- 대상 언어·실행 단위: Rust server MCP discovery/result/session boundary.
- 지배적 위험: resource discovery becoming an unbounded current-catalog listing or exposing storage-derived names/identities.
- 선택한 방법론·패턴: fixed static resource templates only, with empty resource list and exact method schemas.
- 검증 근거·종료 기준: focused session test proves list is empty/static templates contain v2 URI patterns and unknown params fail closed.

## 검증
- [x] RED: `resources/list` returned method-not-found after initialization.
- [x] GREEN: fixed resource discovery session regression passes (4).
- [x] REFACTOR: static discovery owns no storage/usecase access and shares only JSON-RPC success envelope code.
- [x] DOCS: server source index records no-enumeration and no-list-change boundary.
- [x] REVIEW: templates expose only v2 `document/{opaque}` and `asset/{opaque}` URI forms; extra params fail with invalid params.

## 결과
- 변경: `McpResourcesDiscovery` and operation-dispatch routing for exact resource discovery methods.
- 테스트: knowledge session PASS (4); bootstrap PASS (2); process PASS (3).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: cancellation, audit/rate and desktop automatic launch remain.
