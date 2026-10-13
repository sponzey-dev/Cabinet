# 작업 011: Durable Projection Work Metadata Identity
Status: Completed

## 목표와 범위
- [x] occurred-at metadata가 달라도 같은 projection idempotency key를 durable store에서 조회·재설정한다.
- [x] timestamp-bearing event 후 reindex/fanout이 storage conflict 없이 work를 재사용한다.
- 제외: FTS5 query behavior, listener/runtime, unrelated recent-change projection ordering

## 방법 선택
- 현재 순간: `ProjectionWorkIdentity`는 occurred-at을 metadata로 두고 idempotency key에서 제외하지만 durable adapter는 full identity equality를 요구해 timestamp-bearing event 후 untimed reindex를 Conflict로 만든다.
- 대상 언어·실행 단위: Rust durable projection-work adapter와 adapter/usecase/desktop projection regressions
- 지배적 위험: canonical mutation timestamp를 삭제하거나 서로 다른 workspace/document/version/kind/change work를 합치는 것
- 선택한 방법론·패턴: regression RED test, idempotency-key equality only at storage boundary, restart/readback contract test
- 검증 근거·종료 기준: same key/different timestamp가 read·replace되고 distinct change key는 충돌/분리되며 fanout/FTS5 baseline regression이 회복된다.

## 검증
- [x] RED: timestamp-bearing work를 untimed identity로 get하는 regression이 `Conflict`로 실패함을 확인
- [x] GREEN: storage identity comparison을 idempotency key로 제한
- [x] REFACTOR: schema/restart/durable work tests와 desktop fanout/recovery tests 재검증
- [x] DOCS: adapter source index에 timestamp metadata와 idempotency-key boundary를 기록
- [x] REVIEW: timestamp는 record에 보존되고 secret/log/config 추가가 없음을 확인

## 결과
- 변경: durable projection work의 enqueue/get/replace identity comparison을 stable idempotency key로 통일하고 restart regression 추가
- 테스트: durable projection adapter PASS (8); desktop shell lib PASS (21); projection runtime integration PASS (9). Broader suites retain separate recent-changes failure 1 and backup manifest-count failure 1.
- 문서: `crates/cabinet-adapters/src/source.md` 완료
- 위험/다음: task012에서 durable recent-change ordering failure를 분리한다.
