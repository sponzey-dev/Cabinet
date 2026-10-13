# 작업 005: Pending Inbox metadata 기록 경계
Status: Completed

## 목표와 범위
- [x] capture facts로 pending Inbox metadata를 idempotent하게 기록하는 repository port와 usecase를 정의한다.
- [x] duplicate/replay/conflict/unavailable이 typed result가 됨을 RED/GREEN으로 증명한다.
- 제외: document create orchestration, local durable adapter, list/delete/backup.

## 방법 선택
- 현재 순간: claim journal과 Inbox completion은 있으나 document 저장 뒤 pending metadata를 기록할 application boundary가 없다.
- 대상 언어·실행 단위: Rust `cabinet-ports`, `cabinet-usecases`와 focused tests.
- 지배적 위험: retry가 metadata revision을 중복 생성하거나 immutable capture facts를 바꾸는 것.
- 선택한 방법론·패턴: TDD, create-or-existing repository port와 exact identity comparison.
- 검증 근거·종료 기준: fake port test가 create/replay/conflict/unavailable을 증명한다.

## 검증
- [x] RED: pending-record usecase/port API 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: idempotent record contract를 구현하고 2개 focused test를 통과했다.
- [x] REFACTOR: journal claim과 domain `CaptureInboxMetadata::pending`을 재사용한다.
- [x] DOCS: ports/usecases source.md를 동기화했다.
- [x] REVIEW: public DTO와 usecase에 Markdown/body/path/storage implementation이 없다.

## 결과
- 변경: pending create port extension, record usecase, focused test와 source indexes.
- 테스트: `cargo test -p cabinet-usecases --test claim_capture_note_tests --test complete_inbox_item_tests --test record_capture_inbox_metadata_tests --locked --offline` -> PASS (9).
- 문서: ports/usecases source index 완료.
- 위험/다음: task006에서 capture lifecycle의 durable operation state repository 계약을 정의한다.
