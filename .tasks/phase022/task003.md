# 작업 003: 프로세스 간 workspace mutation claim
Status: Completed

## 목표와 범위
- [x] 동일 app root/workspace의 서로 다른 인스턴스·프로세스 mutation은 exclusive lease를 공유한다.
- [x] 경합은 즉시 typed Conflict, storage 오류는 StorageUnavailable이며 guard drop/프로세스 종료 뒤 claim이 해제된다.
- 제외: 참여 writers wiring, journal/reader, UI/runtime command.

## 방법 선택
- 현재 순간: Port와 fake claim은 검증됐지만 실제 공통 workspace adapter가 없다. 기존 document lock은 per-document다.
- 대상 언어·실행 단위: Rust cabinet-adapters, OS file-lock boundary와 synthetic subprocess tests.
- 지배적 위험: 별도 런타임/프로세스가 다른 lock authority를 사용하거나 contention이 무기한 hang.
- 선택한 방법론·패턴: TDD, app-root/workspace별 고정 opaque lock과 RAII lease, nonblocking try_lock.
- 검증 근거·종료 기준: independent instance/process exclusion, other workspace independence, drop/exit release, invalid storage failure tests PASS.

## 검증
- [x] RED: missing local claim adapter로 expected unresolved module.
- [x] GREEN: actual file lock과 process exit release, corrupt namespace/storage failure PASS.
- [x] REFACTOR: Not required: scoped file lease와 nonblocking acquisition만 추가.
- [x] DOCS: adapter source index와 public lease/error 계약.
- [x] REVIEW: no hidden config/global state, opaque lock names, bounded child handshake/cleanup; rustfmt/git diff --check PASS.

## 결과
- 변경: LocalWorkspaceMutationClaim의 OS try_lock/RAII, typed conflict/storage/corrupt-lock error. stable empty lock files와 private creation mode.
- 테스트: `cargo test -p cabinet-adapters --test local_workspace_mutation_claim_tests --locked --offline` -> 5 PASS; helper 1 ignored by main runner but explicitly executed by parent subprocess test. Held child 종료 후 lease 재취득 확인.
- 문서: new adapter/test source index와 construction/I/O/lease invariant 문서화.
- 위험/다음: 모든 participating mutation writer가 이 같은 authority를 사용하도록 Phase 3에서 연결해야 한다.
