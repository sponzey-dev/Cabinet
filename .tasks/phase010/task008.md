# 작업 008: Capture operation 시작 usecase
Status: Completed

## 목표와 범위
- [x] immutable facts journal claim과 initial `Draft` lifecycle record 생성을 idempotent하게 조정한다.
- [x] journal/state mismatch·partial failure가 `RecoveryRequired` 또는 conflict로 fail-closed됨을 RED/GREEN으로 증명한다.
- 제외: body validation, document commit, metadata/projection handoff, durable adapter.

## 방법 선택
- 현재 순간: claim journal과 lifecycle state는 개별 contract만 있고 시작 순서를 조정하지 않는다.
- 대상 언어·실행 단위: Rust `cabinet-usecases`와 focused tests.
- 지배적 위험: journal claim 후 state create 실패를 성공으로 반환하거나 다른 facts로 operation을 재사용하는 것.
- 선택한 방법론·패턴: TDD, idempotent start coordinator with explicit recovery result.
- 검증 근거·종료 기준: fake ports test가 first start, exact replay, conflict와 partial state failure를 증명한다.

## 검증
- [x] RED: start coordinator module 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: claim+state create를 구현하고 3개 focused test를 통과했다.
- [x] REFACTOR: existing claim/state contracts를 재사용했다.
- [x] DOCS: usecases source.md를 동기화했다.
- [x] REVIEW: document body, clock, filesystem, UI/platform dependency가 없다.

## 결과
- 변경: capture start coordinator, focused test와 source index.
- 테스트: `cargo test -p cabinet-usecases --test start_capture_note_operation_tests --locked --offline` -> PASS (3).
- 문서: usecases source index 완료.
- 위험/다음: task009에서 canonical Markdown commit과 projection handoff port를 정의한다.
