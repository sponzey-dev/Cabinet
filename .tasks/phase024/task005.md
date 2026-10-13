# 작업 005: startup import metadata cleanup의 mutation authority
Status: In Progress

## 목표와 범위
- [ ] startup import recovery가 common claim 아래 operation을 재조회하고 영향 target reservation을 검증한다.
- [ ] reserved/unknown metadata와 intent는 보존/유예한다. known current Document·Canvas 참조가 있으면 metadata를 유지한 채 정리를 종료할 수 있다.
- 제외: attachment projection startup recovery, 다른 current writers, 실제 삭제/UI/package.

## 방법 선택
- 현재 순간: import execution은 보호됐다. constructor의 RecoverAssetImportsUsecase는 별도 common claim/reservation 없이 metadata cleanup을 수행하고 Document association count만 사용한다.
- 대상 언어·실행 단위: Rust recovery usecase/ports 및 native startup 실제 저장소.
- 지배적 위험: pending 삭제 metadata의 외부 제거 또는 Canvas가 참조하는 원본 metadata 유실.
- 선택한 방법론·패턴: 실제 reservation/startup 재현 TDD, discovery와 authoritative reload 분리, complete current reference reader와 bounded deferred recovery.
- 검증 근거·종료 기준: pending target/claim conflict no-write, metadata 참조/unknown 보존과 pending 보고, 예약 해제 후 동일 intent 재시작 정리 및 기존 cleanup/staging 회귀.

## 검증
- [x] RED: `startup_import_cleanup_preserves_original_deletion_reserved_metadata_and_intent` exit 101; 실제 startup이 reserved metadata를 제거함을 재현.
- [ ] GREEN: operation 재조회·scope·complete current 참조 검증 후에만 cleanup.
- [ ] REFACTOR: recovery result/error와 DI 경계 최소 정리 및 회귀.
- [ ] DOCS: source/public 계약과 주요 문서의 부분 구현 범위.
- [ ] REVIEW: acquire 순서, authoritative identity, no false zero와 pending app-start 동작.

## 결과
- 변경: Pending
- 테스트: `cargo test -p cabinet-desktop-shell --test asset_import_operation_runtime_tests startup_import_cleanup_preserves --locked --offline` -> FAIL (예상 RED, compile 성공).
- 문서: Pending
- 위험/다음: 예약 target을 정리하려고 app 시작 자체를 무조건 차단하면 삭제 복구 진입을 막는다. 영향 작업은 보존/유예하고 불확실성은 안정적인 상태로 보고한다. metadata cleanup은 paged Document 목록이나 Canvas 제외 count를 삭제 자격으로 쓰지 않는다.
