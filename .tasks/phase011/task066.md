# 작업 066: MCP Asset Metadata Resource Read
Status: Completed

## 목표와 범위
- [x] v2 asset URI `resources/read`를 current safe asset metadata usecase/port와 non-binary MCP resource output으로 연결한다.
- [x] document/asset URI kind routing을 explicit하게 유지하고 attachment bytes/download·path/internal asset ID는 출력하지 않는다.
- 제외: resource list/template, binary/download, attachment mutation, desktop launcher, audit/rate execution.

## 방법 선택
- 현재 순간: document resource read works; asset URI correctly fails closed because MCP port set/executor owns no asset-metadata read port.
- 대상 언어·실행 단위: shared asset metadata usecase, platform personal-local port composition, MCP operation/result mapping.
- 지배적 위험: using document Markdown read for asset metadata or exposing file name/path/binary through resource content.
- 선택한 방법론·패턴: add a distinct asset metadata port/usecase execution branch and safe JSON metadata resource mapper.
- 검증 근거·종료 기준: focused resource-read fixture proves asset URI yields safe metadata only and document URI behavior remains unchanged.

## 검증
- [x] RED: asset URI returned invalid params instead of a safe metadata result.
- [x] GREEN: document/asset resource-read session test passes (3).
- [x] REFACTOR: asset metadata stays an optional distinct port and shared executor output variant; it never reaches document Markdown read.
- [x] DOCS: server/platform/usecase source indexes describe the distinct metadata boundary.
- [x] REVIEW: asset result is `application/json`; fixture asserts no v1 handle, path or internal asset ID escapes.

## 결과
- 변경: asset metadata usecase execution, personal-local asset adapter composition and typed resource result mapping.
- 테스트: knowledge session PASS (3); executor PASS (1); result mapper PASS (1); personal-local ports PASS (1); process PASS (3).
- 문서: server/platform/usecase source indexes updated.
- 위험/다음: resource list/template and package client evidence remain.
