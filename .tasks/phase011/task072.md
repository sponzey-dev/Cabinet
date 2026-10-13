# 작업 072: Actual Personal-Local MCP Read Matrix
Status: Completed

## 목표와 범위
- [x] configured stdio MCP process가 actual personal-local storage에서 search 외 document read, related, recent-change read/query도 safe current-only 결과로 수행한다.
- [x] fixture와 response가 raw root/path/internal ID/version locator를 노출하지 않는다.
- 제외: desktop sidecar delivery, remote listener, write operations, package signing, performance 10k evidence.

## 방법 선택
- 현재 순간: configured process smoke proves search and audit composition, while document/asset resource reads are session-fake tests and related/recent actual-storage evidence is absent.
- 대상 언어·실행 단위: server process integration fixture with platform personal-local projections.
- 지배적 위험: test fixture accidentally bypassing durable catalogs/projections or response leaking storage artifacts.
- 선택한 방법론·패턴: TDD actual app-data root fixture, existing process command and public v2 URI only.
- 검증 근거·종료 기준: one child-process flow obtains safe document/related/recent responses from durable current storage with opaque public URI and no root/path/internal values.

## 검증
- [x] RED: existing process suite contained only bootstrap, empty search and invalid-root cases; no durable document/relation/recent flow existed.
- [x] GREEN: one configured child flow initializes then performs document read, related and recent-change tool calls through public v2 URI (4 process tests pass).
- [x] REFACTOR: fixture writes only existing durable LocalDocumentRepository, FTS5, link and recent-change projections; MCP discovers the opaque URI from the selected index contract.
- [x] DOCS: Not required — production module responsibility and public contract did not change; integration evidence only extends existing process test.
- [x] REVIEW: response excludes app root, `authoring-current`, and `resource:v1:`; current document catalog, relation index and recent projection remain authorities.

## 결과
- 변경: durable personal-local child-process fixture covering document/related/recent MCP flow.
- 테스트: `cargo test -p cabinet-server --test mcp_stdio_process_tests --locked --offline` -> PASS (4); `git diff --check` -> PASS.
- 문서: Not required: production contract unchanged.
- 위험/다음: task070 delivery and Phase 3 endpoint decisions remain independent blockers; performance/package evidence remains.
