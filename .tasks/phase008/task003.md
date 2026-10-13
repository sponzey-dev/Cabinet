# 작업 003: Trusted Access Context Contract
Status: Completed

## 목표와 범위
- [x] authentication adapter가 만들고 usecase가 받는 trusted actor/workspace/audience/scope value contract를 정의한다.
- [x] untrusted request payload가 trusted context의 actor/workspace/audience를 덮어쓸 수 없다는 mapper contract를 테스트한다.
- 제외: credential validation, OAuth, HTTP/MCP listener와 기존 search usecase migration.

## 방법 선택
- 현재 순간: server runtime에는 actor context가 있고 tool mapper가 caller actor/workspace/scope를 보유했으므로 authority mapper까지 같은 task에서 교체했다.
- 대상 언어·실행 단위: Rust, `cabinet-domain` value contract와 focused unit test.
- 지배적 위험: transport credential 또는 caller payload를 domain에 넣거나 public request와 authority를 혼합하는 것.
- 선택한 방법론·패턴: TDD, immutable trusted context with opaque audience/scopes.
- 검증 근거·종료 기준: domain test가 validated values만 context에 보관하고 untrusted payload에 mutation API가 없음을 증명한다.

## 검증
- [x] RED: trusted context constructor와 mapper signature를 요구한 tests가 unresolved/mismatched API로 실패했다.
- [x] GREEN: pure context와 authority-separated mapper를 추가하고 집중 tests를 통과시켰다.
- [x] REFACTOR: UserId, WorkspaceId, ToolScope를 재사용하고 payload scope parser를 제거했다.
- [x] DOCS: domain/adapters source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: transport dependency, secret storage와 actor override surface를 확인했다.

## 결과
- 변경: trusted access domain value와 tool mapper authority boundary.
- 테스트: `cargo test -p cabinet-adapters --test tool_mapper_tests --locked --offline` -> PASS (4); domain focused tests -> PASS (7).
- 문서: `crates/cabinet-domain/src/source.md`, `crates/cabinet-adapters/src/source.md`, declaration docs 완료.
- 위험/다음: existing server runtime과 retrieval usecase migration은 별도 task로 유지한다; task004에서 additive v2 search input contract를 시작한다.
