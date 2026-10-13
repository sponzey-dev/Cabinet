# 작업 057: MCP Knowledge Tool Argument Mapper Contract
Status: Completed

## 목표와 범위
- [x] closed `tools/call` arguments를 existing search/read/related/recent port value objects와 v2 document URI로 변환한다.
- [x] unknown fields, wrong URI kind, invalid cursor/limit/source와 malformed values를 semantic usecase 전에 fail-closed 한다.
- 제외: usecase/storage execution, result/resource output, lifecycle and stdio I/O.

## 검증
- [x] RED: semantic tool argument mapper is absent.
- [x] GREEN: focused v2 URI/limit/source argument tests pass (2).
- [x] DOCS: server source index updated.
