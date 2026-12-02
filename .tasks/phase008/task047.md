# 작업 047: Local V2 Related Knowledge Adapter
Status: Completed

## 목표와 범위
- [x] opaque catalog, current link projection, title reader를 조합하는 local implementation의 선행 계약을 확인한다.
- [x] requested resource와 every candidate의 current catalog 확인만으로는 stale relation을 판정할 수 없음을 source evidence로 확정한다.
- [x] bounded stable related page에 필요한 relation revision manifest 계약을 분리한다.
- 제외: UI graph rewrite, shared collaboration relation service, raw locator transport.

## 방법 선택
- 현재 순간: local read now resolves current opaque resources, but related v2 remains fake/mapper-only.
- 대상 언어·실행 단위: Rust local link/index adapter and port tests.
- 지배적 위험: `list_backlinks` full-scan result leaking deleted candidates, or source/current projection revision mismatch returning partial data.
- 선택한 방법론·패턴: adapter-owned current catalog filtering with no UI inference.
- 검증 근거·종료 기준: bounded same-workspace related output, missing requested resource `NotFound`, deleted candidates omitted, stale relation rejected.

## 검증
- [x] RED: local related adapter is unproven without a relation freshness signal.
- [x] GREEN: source evidence identifies the required projection companion.
- [x] REFACTOR: Not required: audit-only task.
- [x] DOCS: state/task synchronized.
- [x] REVIEW: no locator leak or current/history mixing proposed.

## 결과
- 변경: 없음. audit만 수행했다.
- 테스트: Not run (source-characterization only).
- 문서: task048에 relation revision manifest를 분리했다.
- 발견: `DurableLocalLinkIndex`는 source document별 snapshot과 inbound full scan을 제공하지만 workspace-level revision/freshness record가 없다. 요청/후보의 current catalog 확인만으로 source Markdown links가 변경된 stale projection을 검출할 수 없다.
- 다음: task048에서 replace/delete와 함께 갱신되는 durable link workspace revision manifest를 추가한 후 task049에서 related adapter를 구현한다.
