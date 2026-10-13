# 작업 010: Asset 검색 projection work queue port
Status: Completed

## 목표와 범위

- [x] asset search projection work를 durable하게 enqueue/load/replace할 additive port 계약을 정의한다.
- [x] duplicate enqueue와 expected-state replace의 idempotency·conflict 의미를 contract test로 고정한다.
- 제외: filesystem adapter, worker execution, import/archive composition, asset FTS schema/query.

## 방법 선택

- 현재 순간: task009은 asset ID+digest/tombstone identity를 제공하지만 existing repository는 document/version `ProjectionWork`만 저장한다.
- 대상 언어·실행 단위: ports asset work repository contract and fake contract test.
- 지배적 위험: document repository를 재사용해 asset identity를 손상하거나 durable state semantics 없이 enqueue 오류를 유실하는 것.
- 선택한 방법론·패턴: TDD, additive dependency-inverted repository port, explicit state machine reuse only where type-safe.
- 검증 근거·종료 기준: asset-specific port가 exact asset work identity와 pending/indexing/retry state replacement boundary를 represent한다.

## 검증

- [x] RED: fake repository contract for duplicate enqueue and conditional replacement.
- [x] GREEN: asset work state/value and repository port.
- [x] REFACTOR: asset-specific outcome/error naming과 state machine helper를 focused regression으로 정리했다.
- [x] DOCS: source index·task/state 동기화.
- [x] REVIEW: no filesystem/engine/document-version type or public metadata leakage.

## 결과

- 변경: typed asset work가 its own pending/indexing/retry state machine을 가지며, ports queue가 enqueue/get/expected-state replace/resumable list를 계약으로 제공한다.
- 테스트: asset work 4, asset queue port contract 1 PASS.
- 문서: domain/ports source index 동기화.
- 위험/다음: durable adapter and lifecycle handoff are later tasks.
