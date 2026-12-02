# 작업 025: Related-Knowledge Scope and Error Parity
Status: Completed

## 목표와 범위
- [x] `ListRelatedKnowledge`가 trusted context의 `Read` scope 없이는 port I/O 전에 `AccessDenied`로 실패한다.
- [x] REST v1 related mapper가 shared public error meaning으로 해당 실패를 보존한다.
- 제외: related result serialization, listener, auth provider 및 graph UI.

## 방법 선택
- 현재 순간: read/search usecase는 scope guard를 가지지만 related usecase는 port 호출 전에 scope를 검사하지 않는다.
- 대상 언어·실행 단위: Rust usecase/server mapper with fake port contracts.
- 지배적 위험: 연결 조회가 read 권한 없이 port에 도달하거나 REST adapter가 access denial을 다른 public error로 바꾸는 문제.
- 선택한 방법론·패턴: TDD, usecase pre-I/O guard and total adapter error mapping.
- 검증 근거·종료 기준: missing `Read` scope returns `AccessDenied`, call count remains zero and v1 mapping exposes `PublicKnowledgeError::AccessDenied`.

## 검증
- [x] RED: related usecase has neither scope guard nor public access-denied mapping.
- [x] GREEN: focused usecase and v1 mapper tests pass.
- [x] REFACTOR: authority remains only in `TrustedAccessContext`.
- [x] DOCS: source index and task state synchronized.
- [x] REVIEW: no listener/result framing/sensitive log scope added.

## 결과
- 변경: related usecase가 `Read` scope를 I/O 전에 강제하고 REST v1 related error가 common error와 public error meaning을 보존한다.
- 테스트: `cargo test -p cabinet-usecases --test list_related_knowledge_tests --locked --offline`, `cargo test -p cabinet-server --test v1_related_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: usecases와 server source index 동기화 완료.
- 위험/다음: related result serialization은 다음 public schema task이며 listener는 범위 밖이다.
