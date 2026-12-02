# 작업 011: Desktop migration startup authority
Status: Completed

## 목표와 범위
- [x] actual desktop startup authority가 generic migration ledger가 아닌 document-store completed marker임을 code/test로 고정한다.
- [x] future/unknown marker가 authoritative roots를 만들거나 덮어쓰지 않고 stable fail-closed error로 끝남을 검증한다.
- 제외: generic migration runner를 desktop bootstrap에 추가, 새 migration schema, legacy data format 또는 backup behavior 변경.

## 방법 선택
- 현재 순간: `main.rs`는 `LocalDocumentStoreMigration`을 runtime 전에 실행하고 generic `MigrationRunner`는 platform release-smoke에만 조립된다.
- 대상 언어·실행 단위: desktop Rust integration test and local document-store filesystem adapter.
- 지배적 위험: generic ledger refusal unit evidence를 desktop startup schema safety로 과장하거나, 미래 marker가 clean initialization을 재실행하는 것.
- 선택한 방법론·패턴: TDD characterization; real temporary local store marker with immutable tree snapshot.
- 검증 근거·종료 기준: unsupported marker test가 RED 후 `CorruptedLegacy`와 exact tree preservation을 확인하고 existing startup-order contract와 함께 통과한다.

## 검증
- [x] RED: direct future-marker contract는 없었고 existing strict-marker behavior를 characterization fixture로 고정했다.
- [x] GREEN: marker fixture와 focused desktop migration suite가 통과했다 (7).
- [x] REFACTOR: production behavior를 바꾸지 않고 test fixture만 추가해 재실행했다.
- [x] DOCS: Not required: existing adapter responsibility unchanged; test-only authority evidence.
- [x] REVIEW: marker/root fixture는 temporary path만 쓰고 generic runner가 desktop bootstrap에 없음을 확인했다. targeted `rustfmt --check`은 이번 추가 밖의 기존 formatting drift만 보고했다.

## 결과
- 변경: future document-store marker non-mutating startup contract test
- 테스트: `cargo test -p cabinet-desktop-shell --test document_store_migration_tests` -> PASS (7)
- 문서: Not required
- 위험/다음: packaged UI/restart current-artifact evidence가 다음이다.
