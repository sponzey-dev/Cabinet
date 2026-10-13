# 작업 010: CaptureNote execution orchestration
Status: Completed

## 목표와 범위
- [x] validated Markdown body를 commit→pending metadata→projection handoff→canonical readback 순으로 조정하는 CaptureNote usecase를 정의한다.
- [x] commit 이후 어느 실패도 success로 반환하지 않고 durable state를 `RecoveryRequired`로 남기며 receipt로 재개함을 RED/GREEN으로 증명한다.
- 제외: local adapter wiring, draft persistence/UI, list/delete/backup.

## 방법 선택
- 현재 순간: start/advance/state/metadata/execution ports가 있으나 실제 side-effect request를 수행하는 CaptureNote coordinator가 없다.
- 대상 언어·실행 단위: Rust `cabinet-usecases`와 fake-port focused tests.
- 지배적 위험: body validation이 누락되거나 post-commit failure가 success로 보이거나 search visibility를 commit success의 blocking 조건으로 만드는 것.
- 선택한 방법론·패턴: TDD, explicit stage runner; each successful side effect advances durable state before the next request.
- 검증 근거·종료 기준: fake port test가 success, invalid body, metadata/handoff/readback failure와 exact retry facts를 증명한다.

## 검증
- [x] RED: CaptureNote execution module 부재로 focused test import compile 실패를 확인했다.
- [x] GREEN: 64KiB body policy와 commit/metadata/handoff/readback coordinator, receipt 기반 recovery를 구현하고 5개 focused test를 통과했다.
- [x] REFACTOR: existing start/advance/record contracts와 pure lifecycle event를 재사용했다.
- [x] DOCS: usecases source.md를 동기화했다.
- [x] REVIEW: direct filesystem/Tauri/FTS, raw content log, implicit clock/ID가 없다.

## 결과
- 변경: CaptureNote coordinator, durable commit receipt, recovery usecase, focused tests와 source indexes.
- 테스트: `cargo test -p cabinet-usecases --test capture_note_execution_tests --locked --offline` -> PASS (5).
- 문서: domain/ports/usecases source index 완료.
- 위험/다음: task011에서 capture journal/state/metadata의 local durable adapter를 구현한다.
