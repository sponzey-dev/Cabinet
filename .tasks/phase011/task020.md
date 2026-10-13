# 작업 020: Knowledge Access Audit Test Temporary-root Isolation
Status: Completed

## 목표와 범위
- [x] durable knowledge access audit integration test가 parallel workspace execution에서 unique temporary root를 사용한다.
- [x] focused test가 반복 가능한 상태로 통과한다.
- 제외: audit adapter serialization/production behavior 변경, P3 API audit composition

## 방법 선택
- 현재 순간: full workspace run은 audit append 정상 test에서 `StorageUnavailable`로 실패했지만 focused rerun은 PASS한다. test root가 time-only name이라 parallel collision 가능성이 있다.
- 대상 언어·실행 단위: Rust adapter integration test fixture
- 지배적 위험: actual audit store failure를 test nondeterminism으로 가리는 것
- 선택한 방법론·패턴: test-only unique root using PID + atomic sequence; production adapter remains unchanged
- 검증 근거·종료 기준: focused audit test가 parallel invocation에서도 root collision 없이 allowlisted/restart contract를 확인한다.

## 검증
- [x] RED: workspace execution에서 time-only temporary root flake 확인
- [x] GREEN: process/sequence-scoped root로 parallel focused test 2회 통과
- [x] REVIEW: unavailable directory test의 fail-closed behavior를 유지

## 결과
- 변경: test-only temporary root에 process ID와 atomic sequence를 추가
- 테스트: `cargo test -p cabinet-adapters --test durable_knowledge_access_audit_tests --locked --offline -- --test-threads=2` -> PASS (2), twice
- 문서: Not required — production adapter responsibility unchanged
- 위험/다음: full workspace gate를 rerun해 first-failure masking이 없는지 확인한다.
