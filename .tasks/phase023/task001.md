# 작업 001: 완전한 current Document/Canvas 참조 조회
Status: Completed

## 목표와 범위
- [x] current catalog/version/revision/Ready attachment marker와 association이 일치할 때만 Document 참조 수를 반환한다.
- [x] archived 포함 Canvas current 참조를 더하고 workspace/limit/corrupt/stale 조회를 fail-closed 한다.
- 제외: Search presence, 참여 writer 조립, Tauri/Assets/package.

## 방법 선택
- 현재 순간: Port 계약은 있고 실제 reader는 없다. 기존 association list는 silently truncated, marker는 revision만 포함한다.
- 대상 언어·실행 단위: Rust cabinet-adapters synthetic filesystem integration.
- 지배적 위험: 부분 association 목록이나 stale marker를 참조 없음으로 오인해 사용 중 원본 삭제.
- 선택한 방법론·패턴: TDD, current identity와 Ready marker guard, bounded complete workspace association snapshot, canonical Canvas current query.
- 검증 근거·종료 기준: referenced/zero/history-only/archived/workspace/limit/stale/schema/corruption tests 및 영향 adapter regressions PASS.

## 검증
- [x] RED: fixture API 오류 정정 뒤 unresolved reader module 단일 예상 실패 확인.
- [x] GREEN: 14 functional tests; complete/error, current/history 분리, archived Canvas, stale/unknown/corrupt/limits.
- [x] REFACTOR: bounded snapshot I/O와 existing codec 재사용; timestamp-only fixture 충돌을 test-name 격리로 수정. 영향 regression 24/24 PASS.
- [x] DOCS: adapter index와 current query/claim/error 계약, PROJECT.
- [x] REVIEW: canonical path/record/revision, actual read bounds, no body/history scan; git diff --check PASS.

## 결과
- 변경: LocalCurrentAssetReferenceReader, complete association snapshot, exact current Canvas revision query, bounded snapshot I/O 및 codec/metadata identity guards.
- 테스트: cabinet-adapters focused 7 suites 38/38 PASS (`local_current_asset_reference_reader_tests` 14, related 24; locked/offline). 별도 release/serial performance 1/1 PASS: 50 documents/50 associations/5 archived Canvas, 5 warmups/20 samples p95 13.902ms. macOS 27.0.1 arm64, rustc 1.94.0; small fixture이며 10k/release certification은 아니다.
- 문서: source index/public boundary 및 PROJECT current evidence 동기화.
- 위험/다음: Search presence와 runtime 참여 경계는 별도 task.
