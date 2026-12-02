# 작업 007: Capture lifecycle advance usecase
Status: Completed

## 목표와 범위
- [x] durable capture state를 load하고 typed event를 적용한 뒤 expected-state CAS로 저장하는 usecase를 정의한다.
- [x] missing/stale/unavailable과 RecoveryRequired repair 전이를 RED/GREEN으로 증명한다.
- 제외: command side effect 실행, document commit, metadata persistence, local adapter.

## 방법 선택
- 현재 순간: pure transition과 durable state port가 분리되어 있으며 application orchestration이 없다.
- 대상 언어·실행 단위: Rust `cabinet-usecases`와 focused tests.
- 지배적 위험: adapter가 transition 규칙을 재구현하거나 stale operation이 더 최신 recovery state를 덮는 것.
- 선택한 방법론·패턴: TDD, load→pure transition→CAS usecase with explicit transition DTO.
- 검증 근거·종료 기준: fake state port test가 valid advance, repair, stale/missing/unavailable을 증명한다.

## 검증
- [x] RED: advance usecase module 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: load/transition/CAS orchestration을 구현하고 2개 focused test를 통과했다.
- [x] REFACTOR: domain transition과 side-effect request를 output에 그대로 전달한다.
- [x] DOCS: usecases source.md를 동기화했다.
- [x] REVIEW: Tauri/storage/body/clipboard가 usecase에 없다.

## 결과
- 변경: lifecycle advance usecase, focused test와 source index.
- 테스트: `cargo test -p cabinet-usecases --test advance_capture_note_operation_tests --locked --offline` -> PASS (2).
- 문서: usecases source index 완료.
- 위험/다음: task008에서 journal claim과 initial durable lifecycle record를 함께 시작한다.
