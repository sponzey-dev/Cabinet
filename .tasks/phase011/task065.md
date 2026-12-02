# 작업 065: MCP Document Resource Read
Status: Completed

## 목표와 범위
- [x] `resources/read`의 v2 document URI를 typed current-document read usecase와 embedded Markdown resource result로 연결한다.
- [x] malformed/non-document resource URI는 port 호출 전에 safe invalid-params error가 되며 lifecycle guard는 유지한다.
- 제외: asset resource read, resource list/template, attachment bytes/download, audit/rate execution과 desktop launcher.

## 방법 선택
- 현재 순간: `cabinet.read_document` tool has typed document read and result mapping, but advertised `resources/read` has no dispatcher.
- 대상 언어·실행 단위: Rust server MCP operation/session boundary.
- 지배적 위험: `resources/read` accepting a v1 handle or asset URI as a document, or duplicating storage/current-read rules.
- 선택한 방법론·패턴: exact method mapper reusing the existing v2 URI decoder, shared executor and result mapper; session routes methods without storage knowledge.
- 검증 근거·종료 기준: focused session test proves document URI resource read uses injected port; malformed/asset URI cannot call it.

## 검증
- [x] RED: operation-capable session returned method-not-found for `resources/read`.
- [x] GREEN: focused session resource-read regression passes (3 session tests).
- [x] REFACTOR: shares v2 URI decoder, `ReadDocument` executor input and result mapper with tool call.
- [x] DOCS: server source index records document-only resource-read boundary.
- [x] REVIEW: asset URI fails as invalid params before the injected read port; Markdown stays canonical presentation output.

## 결과
- 변경: document `resources/read` branch in the injected operation dispatcher and session regression coverage.
- 테스트: knowledge session PASS (3); configured process PASS (3).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: asset resource read follows through its own metadata port.
