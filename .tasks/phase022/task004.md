# 작업 004: durable 원본 삭제 journal과 reservation
Status: Completed

## 목표와 범위
- [x] operation/version/target/checkpoint를 재시작 후 그대로 읽고 같은 asset의 중복 reservation을 원자적으로 거부한다.
- [x] expected-state/immutable facts guard, complete active listing, corrupt/unknown schema fail-closed와 Completed reservation resolve를 구현한다.
- 제외: current reference reader, 참여 writers 연결, Tauri/UI/package.

## 방법 선택
- 현재 순간: repository Port와 command fake는 통과했고 actual workspace claim adapter가 있다. deletion journal adapter는 없다.
- 대상 언어·실행 단위: Rust cabinet-adapters filesystem persistence with explicit schema/checksum mapper.
- 지배적 위험: 부분/손상 journal을 참조 없음으로 취급하거나 별도 runtime이 동시에 asset을 예약.
- 선택한 방법론·패턴: TDD, journal 전용 workspace OS claim, immutable record와 atomic write/directory sync.
- 검증 근거·종료 기준: restart/idempotency/CAS/unique reservation/recovery checkpoint/complete limit/corruption tests PASS.

## 검증
- [x] RED: missing durable deletion repository로 expected unresolved module.
- [x] GREEN: schema/checksum/identity/checkpoint/CAS/unique reservation/restart/limit/storage matrix 10/10 PASS.
- [x] REFACTOR: bounded 16KiB decode와 schema mapper; directory-sync를 app root까지 수행.
- [x] DOCS: adapter source index와 public storage/error/OS authority 계약.
- [x] REVIEW: nonterminal record가 reservation, Completed 단일 atomic replace가 resolve; complete/error reads, no product payload; rustfmt/git diff --check PASS.

## 결과
- 변경: DurableAssetOriginalDeletionOperationRepository와 schema 1 envelope/checksum, 별도 journal OS claim, immutable/transition CAS, atomic file+directory sync. ID/path mismatch와 부정 checkpoint는 손상으로 거부.
- 테스트: `cargo test -p cabinet-adapters --test durable_asset_original_deletion_operation_repository_tests --test local_workspace_mutation_claim_tests --locked --offline` -> journal 10/10, claim 5 PASS + subprocess helper 1 parent-executed. 두 독립 writer의 동일 asset 예약 성공은 한 개뿐이며 외부 common claim과 journal claim은 충돌하지 않는다.
- 문서: new adapter/tests source index, codec/durability/lease 계약; PROJECT local evidence 갱신.
- 위험/다음: journal은 reservation authority이며 이후 participating writer들이 이를 조회/존중해야 한다.
