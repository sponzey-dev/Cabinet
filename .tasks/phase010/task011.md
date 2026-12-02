# 작업 011: Local durable Capture operation adapter

Status: Completed

## 목표와 범위

- [x] capture journal, operation state, Inbox metadata ports의 versioned local durable adapter를 구현한다.
- [x] restart 뒤 claim/state/receipt/metadata가 동일하게 readback되고 corrupt record가 fail-closed 됨을 RED/GREEN으로 증명한다.
- 제외: backup package integration, Inbox list query, desktop/native UI.

## 방법 선택

- 현재 순간: Capture domain/usecase contracts와 fakes만 있고 local filesystem persistence adapter가 없다.
- 대상 언어·실행 단위: Rust `cabinet-adapters` with temporary-directory integration tests.
- 지배적 위험: non-atomic write가 partial state를 성공처럼 보이게 하거나 raw body가 capture metadata에 저장되는 것.
- 선택한 방법론·패턴: TDD, atomic replacement, versioned bounded record with typed corruption error.
- 검증 근거·종료 기준: restart/readback, idempotent replay, corruption tests가 all three port contracts를 구현함을 증명한다.

## 검증

- [x] RED: local capture adapter가 없어 integration test가 실패한다.
- [x] GREEN: journal/state/metadata atomic adapter와 focused tests를 통과시킨다.
- [x] REFACTOR: existing local document store patterns와 capture storage root를 재사용한다.
- [x] DOCS: adapters source.md를 동기화한다.
- [x] REVIEW: no raw Markdown/clipboard/path leakage, no hidden global config.

## 결과

- 변경: `LocalCaptureNoteStore`가 capture journal/state/Inbox metadata port를 versioned JSON과 atomic write로 구현했다. read I/O 실패와 malformed record를 서로 다른 typed failure로 반환한다.
- 테스트: RED module-missing 확인 후 `cargo test -p cabinet-adapters --test local_capture_note_store_tests --locked --offline` -> PASS (3)
- 문서: `crates/cabinet-adapters/src/source.md` 동기화 완료.
- 위험/다음: file-level CAS는 단일 local app process의 coordinator 계약에 의존한다. 다음 task에서 Inbox query와 current catalog join을 추가한다.