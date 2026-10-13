# 작업 014: Asset projection recovery handoff
Status: Completed

## 목표와 범위

- [x] asset import/archive/delete의 queue enqueue 실패를 durable recovery record로 보존하고 같은 operation에서 재개할 수 있게 한다.
- [x] recovery replay가 duplicate projection work를 만들지 않는 것을 focused test로 고정한다.
- 제외: generation activation, background scheduling UI, remote delivery.

## 방법 선택

- 현재 순간: canonical mutation 뒤 queue 실패는 `RecoveryRequired`로 보이지만 durable retry intent가 없다.
- 대상 언어·실행 단위: Rust asset projection recovery port, usecase handoff and durable adapter.
- 지배적 위험: canonical commit을 rollback하거나 recovery replay가 duplicate work와 visibility leak를 만드는 것.
- 선택한 방법론·패턴: TDD, idempotent operation identity, post-commit durable recovery record.
- 검증 근거·종료 기준: enqueue failure persists a non-secret recovery record; replay enqueues exactly one typed work then marks recovery complete.

## 검증

- [x] RED: durable recovery save/replay idempotency tests.
- [x] GREEN: recovery port, local durable adapter and handoff integration.
- [x] REFACTOR: focused regression; replay treats an existing queue work as successful without duplication.
- [x] DOCS: source index와 task/state 동기화.
- [x] REVIEW: no canonical rollback, no raw metadata/log leakage, recovery operation is bounded and fail-closed.

## 결과

- 변경: durable fallback adapter, replay usecase, and import/archive/delete handoff integration.
- 테스트: domain 5, adapter 1, usecase 13 focused tests PASS.
- 문서: domain/ports/adapters/usecases source index synchronized.
- 위험/다음: recovery intent storage itself unavailable이면 canonical mutation remains successful and reports RecoveryRequired.
