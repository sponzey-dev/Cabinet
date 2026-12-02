# 작업 013: Local durable Inbox index
Status: Completed

## 목표와 범위
- [x] local capture metadata를 newest-first, status-filtered, opaque-cursor Inbox page로 제공한다.
- [x] restart, malformed cursor/record, pending/processed filter와 page limit을 adapter integration test로 검증한다.
- 제외: delete fan-out, backup/restore package, React/native presentation.

## 방법 선택
- 현재 순간: point-read metadata store와 usecase query contract는 있으나 durable bounded page reader가 없다.
- 대상 언어·실행 단위: Rust `cabinet-adapters` temporary-directory integration tests.
- 지배적 위험: whole-history/body scan, metadata file enumeration order 의존, raw document ID를 cursor로 노출, corrupt candidate를 silently skip.
- 선택한 방법론·패턴: capture metadata storage root만 read하고 parsed metadata의 capture time + opaque record token으로 deterministic ordering/pagination한다.
- 검증 근거·종료 기준: restart, filter, pagination, malformed input/record fail-closed focused tests가 통과한다.

## 검증
- [x] RED: reader implementation 부재를 integration test로 확인한다.
- [x] GREEN: bounded page reader와 focused tests를 통과시킨다.
- [x] REFACTOR: `LocalCaptureNoteStore` schema/atomic conventions을 재사용한다.
- [x] DOCS: adapters/ports source.md와 task result를 동기화한다.
- [x] REVIEW: cursor/body/path/internal ID leakage와 history scan이 없다.

## 결과
- 변경: metadata-only directory를 schema 검증해 newest-first/status-filtered page로 반환하는 `CaptureInboxMetadataPageReader`를 구현했다. cursor는 document ID를 포함하지 않는 versioned offset token이다.
- 테스트: RED missing reader 확인 후 `cargo test -p cabinet-adapters --test local_capture_note_store_tests --locked --offline` -> PASS (5)
- 문서: adapters/ports source.md 동기화 완료.
- 위험/다음: current deletion fan-out과 backup package inclusion은 후속 task에서 다룬다.
