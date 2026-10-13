# 작업 012: Asset metadata projection handoff
Status: Completed

## 목표와 범위

- [x] local asset metadata create/archive/delete 성공 경계가 typed asset search work를 durable queue에 enqueue하도록 연결한다.
- [x] enqueue 실패가 canonical asset mutation을 rollback하지 않되 retryable recovery outcome으로 관찰되는 것을 usecase test로 고정한다.
- 제외: queue worker execution, asset FTS query, UI composition and generation activation.

## 방법 선택

- 현재 순간: task009~011은 asset work와 durable queue를 제공하지만 catalog mutation lifecycle은 이를 호출하지 않는다.
- 대상 언어·실행 단위: asset lifecycle usecase/runtime handoff and injected queue port.
- 지배적 위험: canonical asset commit을 projection failure로 rollback하거나 enqueue failure를 fire-and-forget으로 유실하는 것.
- 선택한 방법론·패턴: TDD, post-commit fallible dispatch, explicit retryable outcome.
- 검증 근거·종료 기준: successful catalog mutation produces exactly one typed work; queue failure preserves canonical outcome and exposes recovery required/retryable result.

## 검증

- [x] RED: post-commit enqueue success/failure import usecase tests.
- [x] GREEN: import metadata-create와 reference-count-guarded delete handoff dependency and outcome mapping.
- [x] REFACTOR: SHA-256 metadata digest/tombstone mapper와 explicit `RecoveryRequired` handoff를 focused regression으로 정리했다.
- [x] DOCS: domain/ports/adapters/usecases source index·task/state 동기화.
- [x] REVIEW: create/archive/delete path에서 no canonical rollback, raw metadata logging, document work reuse or UI change.

## 결과

- 변경: import은 metadata digest upsert work를, archive와 reference 없는 metadata remove는 tombstone work를 canonical commit 뒤 enqueue한다. archive lifecycle은 versioned durable catalog에 보존된다. queue failure는 canonical output을 보존하고 `RecoveryRequired`로 반환한다.
- 테스트: asset import 6, asset lifecycle 6, durable catalog 4, domain catalog 2 PASS.
- 문서: domain/ports/adapters/usecases source index 동기화.
- 위험/다음: queue worker/FTS integration과 durable recovery record remain later.
