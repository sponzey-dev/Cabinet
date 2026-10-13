# 작업 009: List Related Knowledge Contract
Status: Completed

## 목표와 범위
- [x] opaque resource handle과 trusted context로 current relation을 조회하는 v2 port/usecase DTO를 정의한다.
- [x] relation kind, bounded result와 inaccessible/deleted/stale relation fail-closed 의미를 고정한다.
- 제외: graph renderer/layout, backlink index migration, history relation, REST/MCP serializer와 production adapter.

## 방법 선택
- 현재 순간: legacy link/graph ports use internal document identifiers and path-oriented records; v2 safe relation boundary가 없다.
- 대상 언어·실행 단위: Rust, ports/usecases additive v2 contract and focused fake-port test.
- 지배적 위험: stale/deleted node를 relation으로 재노출하거나 relation result에 raw path/ID를 포함하는 것.
- 선택한 방법론·패턴: TDD, trusted context + opaque resources + bounded current relation page.
- 검증 근거·종료 기준: tests가 current-only relation, not-found/stale errors와 safe reference result를 증명한다.

## 검증
- [x] RED: `knowledge_related` module import failure를 확인했다.
- [x] GREEN: port/usecase value와 focused tests를 통과시켰다.
- [x] REFACTOR: legacy link/graph를 변경하지 않고 additive v2 module 경계를 유지했다.
- [x] DOCS: affected source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: current/deleted relation, raw locator, transport/framework import와 log privacy를 확인했다.

## 결과
- 변경: `knowledge_related` port와 `list_related_knowledge` usecase를 추가했다.
- 테스트: focused 2+2, `cabinet-ports` package, `cabinet-usecases` package PASS; `git diff --check` PASS.
- 문서: ports/usecases source index 및 public declaration comments 동기화 완료.
- 위험/다음: production relation adapter와 REST/MCP serializer는 명시적으로 후속 범위다.
