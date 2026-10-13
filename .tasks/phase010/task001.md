# 작업 001: Capture lifecycle과 immutable facts
Status: Completed

## 목표와 범위
- [x] capture origin, immutable facts, lifecycle transition의 순수 domain 계약을 정의한다.
- [x] invalid input과 cancel/recovery 상태 전이를 RED/GREEN으로 증명한다.
- 제외: document commit, metadata persistence, Tauri/UI, draft storage.

## 방법 선택
- 현재 순간: CaptureNote와 capture lifecycle source/test가 없다; 기존 document revision은 별도 idempotent journal을 가진다.
- 대상 언어·실행 단위: Rust `cabinet-domain`과 단위 테스트.
- 지배적 위험: platform/storage 개념이 domain contract로 새거나 retry 시 immutable facts가 바뀌는 것.
- 선택한 방법론·패턴: TDD, immutable value object와 pure finite-state transition.
- 검증 근거·종료 기준: `capture_note_tests`가 validation·cancel·recovery transition을 검증하고 domain에 외부 의존성이 없다.

## 검증
- [x] RED: `capture_note` module 부재로 import compile 실패를 확인했다.
- [x] GREEN: 최소 domain types와 pure transition을 구현하고 4개 집중 테스트를 통과했다.
- [x] REFACTOR: lifecycle helper를 분리하고 rustfmt 뒤 재검증했다.
- [x] DOCS: `crates/cabinet-domain/src/source.md`를 계약과 파일 목록에 동기화했다.
- [x] REVIEW: domain 외부 import·민감 body field·whitespace 오류가 없다.

## 결과
- 변경: `capture_note.rs`, module export, focused test와 source index.
- 테스트: `cargo test -p cabinet-domain --test capture_note_tests --locked --offline` -> PASS (4).
- 문서: domain source index 완료.
- 위험/다음: task002에서 facts와 lifecycle을 durable ports/usecase에 연결한다.
