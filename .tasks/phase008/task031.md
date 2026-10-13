# 작업 031: Workspace-Bound Opaque Resource Contract
Status: Completed

## 목표와 범위
- [x] public read/search/related mapper가 resource handle의 workspace authorization을 common port/usecase boundary에만 위임함을 계약 테스트로 고정한다.
- [x] mapper가 request payload의 workspace selector를 허용하지 않음을 확인한다.
- 제외: membership store, server authentication, listener and deployment.

## 방법 선택
- 현재 순간: trusted context and audience guards exist; resource handles remain opaque and workspace authorization must stay in permission-aware ports.
- 대상 언어·실행 단위: Rust port/usecase/mapper contract tests.
- 지배적 위험: adapter adds a caller-controlled workspace field or assumes handle parsing can authorize cross-workspace access.
- 선택한 방법론·패턴: TDD, trusted-context-only authority and fake permission-aware port.
- 검증 근거·종료 기준: no public workspace input; cross-workspace authorization is represented as safe denied/not-found port result.

## 검증
- [x] Characterization: current port contracts already represent inaccessible resources as `NotFound` and receive trusted context.
- [x] GREEN: focused tests pass.
- [x] REFACTOR: no resource handle decoding or auth implementation is introduced.
- [x] DOCS: Not required: existing ports/adapters source indexes already state the boundary and no responsibility changed.
- [x] REVIEW: no listener, identity provider or sensitive log scope added.

## 결과
- 변경: 없음. Existing opaque handle and trusted-context boundary was characterized rather than duplicated.
- 테스트: `cargo test -p cabinet-ports --test knowledge_read_contract_tests --test knowledge_related_contract_tests --locked --offline`, `cargo test -p cabinet-usecases --test read_current_knowledge_tests --test list_related_knowledge_tests --locked --offline`, `cargo test -p cabinet-adapters --test mcp_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: 변경 불필요: relevant source indexes and port doc comments already match the verified contract.
- 위험/다음: Actual workspace membership authorization remains a future permission-aware port implementation, not a mapper concern.
