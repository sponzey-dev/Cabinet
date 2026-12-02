# 작업 014: Capture metadata deletion fan-out
Status: Completed

## 목표와 범위
- [x] current document delete의 post-delete capture metadata cleanup port와 idempotent fan-out/recovery contract를 만든다.
- [x] capture metadata가 없는 일반 문서는 no-op이고, cleanup 실패는 delete를 성공으로 보고하지 않음을 focused test로 증명한다.
- 제외: filesystem cleanup adapter, backup package integration, UI.

## 방법 선택
- 현재 순간: Inbox query는 current pointer로 stale item을 숨기지만, capture metadata cleanup과 delete operation recovery는 연결되지 않았다.
- 대상 언어·실행 단위: Rust domain/ports/usecases focused tests.
- 지배적 위험: current delete 이후 metadata만 남긴 채 성공을 반환하거나 history/shared asset까지 삭제하는 것.
- 선택한 방법론·패턴: existing expected-current-version delete orchestration에 independent capture metadata cleanup port를 post-delete idempotent fan-out으로 추가한다.
- 검증 근거·종료 기준: missing/no-op, cleanup failure/retry, error code와 no history mutation boundary가 focused tests로 증명된다.

## 검증
- [x] RED: new port/usecase test was added as the contract characterization; no pre-existing integration seam existed.
- [x] GREEN: typed cleanup/recovery contract와 focused tests를 통과시킨다.
- [x] REFACTOR: current delete와 independent post-delete fan-out boundary를 유지한다.
- [x] DOCS: changed source.md를 동기화한다.
- [x] REVIEW: metadata cleanup이 current catalog/history/asset 원본을 직접 삭제하지 않는다.

## 결과
- 변경: `CaptureInboxMetadataDeletionPort`와 cleanup usecase를 추가했다. missing은 no-op이고 storage/corruption 실패는 `RecoveryRequired`다.
- 테스트: `cargo test -p cabinet-usecases --test cleanup_deleted_capture_inbox_metadata_tests --locked --offline` -> PASS (2)
- 문서: ports/usecases source.md 동기화 완료.
- 위험/다음: local cleanup adapter와 existing delete composition wiring은 후속 task에서 구현한다.
