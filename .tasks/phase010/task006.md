# 작업 006: Capture durable operation state 계약
Status: Completed

## 목표와 범위
- [x] capture facts와 lifecycle state를 operation ID로 durable compare-and-replace하는 port 계약을 정의한다.
- [x] stale state, replay, unavailable을 fail-closed로 처리하는 focused contract test를 작성한다.
- 제외: local adapter, document commit/projection orchestration, draft storage.

## 방법 선택
- 현재 순간: facts journal은 있지만 capture lifecycle 단계와 RecoveryRequired 재개 지점이 durable하게 기록되지 않는다.
- 대상 언어·실행 단위: Rust `cabinet-ports`와 focused contract tests.
- 지배적 위험: post-commit 실패가 성공으로 보이거나 retry가 잘못된 lifecycle state에서 재개되는 것.
- 선택한 방법론·패턴: TDD, typed operation record와 expected-state compare-and-replace.
- 검증 근거·종료 기준: fake repository test가 operation identity, stale transition, recovery state preservation을 증명한다.

## 검증
- [x] RED: capture operation state port 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: record/read/CAS contract와 typed fail-closed error를 구현하고 3개 focused test를 통과했다.
- [x] REFACTOR: facts journal은 identity, state port는 recovery stage를 소유하게 분리했다.
- [x] DOCS: ports source.md를 동기화했다.
- [x] REVIEW: body/draft/path/concrete storage API가 contract에 없다.

## 결과
- 변경: durable capture state port, contract test와 source index.
- 테스트: `cargo test -p cabinet-ports --test capture_note_operation_state_contract_tests --locked --offline` -> PASS (3).
- 문서: ports source index 완료.
- 위험/다음: task007에서 stored lifecycle state를 pure transition과 CAS로 전진시킨다.
