# 작업 048: Durable Local Relation Revision Manifest
Status: Completed

## 목표와 범위
- [x] local link projection replace/delete와 함께 갱신되는 workspace relation revision manifest를 만든다.
- [x] manifest는 relation snapshot content digest와 monotonic opaque revision만 보관하며 document path/body/version을 저장하지 않는다.
- [x] corrupt/missing manifest with nonempty link projections is fail-closed로 판정할 수 있게 한다.
- 제외: related UI, link engine replacement, shared server relation store.

## 방법 선택
- 현재 순간: link snapshots have no workspace revision, so a v2 related port cannot distinguish a current page from stale relations.
- 대상 언어·실행 단위: Rust durable local link index plus contract tests.
- 지배적 위험: query-time full scan to compute freshness, or storing raw markdown/path in the manifest.
- 선택한 방법론·패턴: write-side workspace revision manifest with atomic replacement.
- 검증 근거·종료 기준: replace/delete updates opaque revision over restart; missing/corrupt manifest fails closed; manifest has no raw locator/content.

## 검증
- [x] RED: relation revision manifest tests
- [x] GREEN: durable link index manifest lifecycle
- [x] REFACTOR: source index/documentation
- [x] DOCS: state/task synchronized
- [x] REVIEW: no query-time full scan or raw locator leak

## 결과
- 변경: `DurableLocalLinkIndex` writes a workspace manifest after link replace/delete. It contains hashed projection digest and opaque monotonic revision; read returns a source revision without scanning link snapshots.
- 테스트: durable link index regression and manifest lifecycle -> PASS (6); `cargo fmt`, `git diff --check` -> PASS.
- 문서: adapters source index를 갱신했다.
- 위험/다음: manifest only establishes relation freshness. task049 still must authorize requested/current candidates and map direction to the public related contract.
