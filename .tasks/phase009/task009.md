# 작업 009: Asset 검색 projection 입력 계약
Status: Completed

## 목표와 범위

- [x] asset metadata create/archive/delete를 stable asset identity와 metadata digest/tombstone으로 표현하는 additive search projection work contract를 만든다.
- [x] document/version identity를 asset work에 재사용하지 않는다는 경계를 계약 테스트로 고정한다.
- 제외: asset FTS schema/query, import/archive lifecycle wiring, production composition and durable manifest.

## 방법 선택

- 현재 순간: document search는 existing `ProjectionWorkIdentity`를 재사용하지만 asset search는 request-time catalog scan이며 durable metadata work identity가 없다.
- 대상 언어·실행 단위: domain/ports additive asset projection work value and tests.
- 지배적 위험: asset change를 document/version으로 위장하거나 unsafe filename/path metadata를 public work input에 넣는 것.
- 선택한 방법론·패턴: TDD, explicit value object, typed mutation/tombstone identity.
- 검증 근거·종료 기준: create/update/delete asset work가 digest/tombstone으로 deterministic identity를 만들고 invalid identity/data fails closed.

## 검증

- [x] RED: stable asset identity/digest/tombstone contract tests.
- [x] GREEN: additive asset projection work value.
- [x] REFACTOR: SHA-256 shape validator와 kind-discriminated idempotency key를 정리하고 focused regression을 통과했다.
- [x] DOCS: source index·task/state 동기화.
- [x] REVIEW: no document/version masquerade, path/raw metadata or adapter I/O.

## 결과

- 변경: `AssetSearchProjectionWork`가 `AssetId`와 metadata digest 또는 delete tombstone을 typed change로 보유한다. internal idempotency key는 operation kind와 value를 모두 구분한다.
- 테스트: asset projection work 3, existing projection work 6 PASS.
- 문서: domain source index 동기화.
- 위험/다음: lifecycle enqueue and FTS schema remain later tasks.
