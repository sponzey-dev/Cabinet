# 작업 017: Versioned REST Current Knowledge Read Mapper
Status: Completed

## 목표와 범위
- [x] opaque resource handle과 trusted context로 current Markdown을 읽는 v1 REST mapper를 additive하게 정의한다.
- [x] inaccessible/missing not-found, stale failure와 no path/version/storage locator response를 contract test로 고정한다.
- 제외: listener/runtime registration, history read, write API, OpenAPI generation과 MCP listener.

## 방법 선택
- 현재 순간: task016이 search surface를 safe mapper로 분리했지만 v1 current knowledge read public boundary는 없다.
- 대상 언어·실행 단위: Rust, cabinet-server v1 mapper plus focused fake-port test.
- 지배적 위험: current/history 혼합 또는 raw version/path leakage가 safe search handle follow-up에 재도입되는 것.
- 선택한 방법론·패턴: TDD, transport-neutral input + ReadCurrentKnowledge usecase mapper.
- 검증 근거·종료 기준: opaque input/output, not-found/stale error parity와 no authority payload are testable without listener.

## 검증
- [x] RED: v1 current read mapper API 부재를 확인했다.
- [x] GREEN: minimal mapper and focused tests passed.
- [x] REFACTOR: search/read mapper naming을 additive하게 유지하고 legacy routes를 분리했다.
- [x] DOCS: server source index and declaration docs를 동기화했다.
- [x] REVIEW: current-only, raw locator/log leakage, trusted context and no-listener boundary를 확인했다.

## 결과
- 변경: trusted-context-only v1 current knowledge mapper를 추가했다.
- 테스트: focused 2, `cargo test -p cabinet-server --locked --offline` PASS; `git diff --check` PASS.
- 문서: server source index 및 declaration comments 동기화 완료.
- 위험/다음: protocol schema snapshot/MCP read-search mapper가 후속 범위다.
