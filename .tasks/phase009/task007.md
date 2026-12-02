# 작업 007: 검색 projection tag 입력 계약
Status: Completed

## 목표와 범위

- [x] current Markdown parser의 bounded tag metadata를 document search projection record로 전달한다.
- [x] tag 입력이 없는 기존 projection write는 빈 metadata로 결정적으로 동작하게 한다.
- 제외: asset metadata work, FTS production composition, durable generation manifest/restart recovery.

## 방법 선택

- 현재 순간: `SearchProjectionWriter`는 parser 결과를 버리고 title/path/body만 legacy `SearchDocumentRecord`에 전달한다.
- 대상 언어·실행 단위: ports search projection value와 usecase `SearchProjectionWriter`.
- 지배적 위험: parser/engine 타입 또는 unbounded raw tag가 port와 public output으로 새는 것.
- 선택한 방법론·패턴: TDD, bounded value mapper, existing projection work reuse.
- 검증 근거·종료 기준: parser tag가 record로 전달되고 legacy constructor는 deterministic empty metadata를 만들며 writer tests가 stale/version guard를 유지한다.

## 검증

- [x] RED: parser tag propagation과 normalization/bound failure tests.
- [x] GREEN: additive projection record metadata와 writer mapper.
- [x] REFACTOR: projection tag value가 document-order duplicate를 제거하고 existing constructor는 empty tags를 보존한다.
- [x] DOCS: source index와 task/state 동기화.
- [x] REVIEW: no parser/engine/public DTO leakage, no path-based tag inference.

## 결과

- 변경: `SearchDocumentRecord`가 bounded `SearchProjectionTag` metadata를 additive로 소유하고 `SearchProjectionWriter`가 canonical `ParsedMarkdown` tag를 mapper로 전달한다.
- 테스트: ports tag contract 4, writer 4, FTS seam 7 PASS.
- 문서: ports/usecases source index 동기화.
- 위험/다음: FTS schema/query가 이 metadata를 index할 경로, asset metadata work와 durable adapter lifecycle은 별도 task로 유지한다.
