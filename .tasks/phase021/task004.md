# 작업 004: 원본 삭제 미리보기 usecase
Status: Completed

## 목표와 범위
- [x] 기존 metadata/catalog와 `CurrentAssetReferenceReader`를 묶는 read-only preview usecase를 추가한다.
- [x] D1에 따라 current Document/Canvas 참조가 0일 때만 삭제 가능 preview를 반환하며 reader error는 차단 결과로 보존한다.
- 제외: destructive command, filesystem/metadata/search writes, UI/Tauri wiring, real local reader/lock.

## 방법 선택
- 대상: `cabinet-usecases` preview input/output/error 및 fake-port integration tests.
- 위험: stale preview를 command 권한으로 오인하거나 query failure를 “미사용”으로 표시하는 것.
- TDD: zero/positive refs와 query/storage failure cases를 먼저 작성한 뒤 최소 read-only usecase를 구현한다.
- 종료: output은 confirmation에 필요한 safe metadata, current counts, eligibility만 주고 어떠한 mutation port도 호출하지 않는다.

## 검증
- [x] RED: focused preview test가 미정의 usecase module로 실패.
- [x] GREEN: eligibility와 fail-closed error tests PASS.
- [x] REVIEW: preview는 command의 final guard를 대체하지 않는다고 명시하고 metadata/read errors도 fail closed 한다.
- [x] DOCS: usecase `source.md`, state/context, 이 task 갱신.

## 결과
- 변경: read-only `PreviewOriginalAssetDeletionUsecase` 추가. Metadata/reference read failure를 typed error로 반환하며 preview eligibility는 advisory이고 output version을 expected command version으로 제공한다.
- 테스트: RED `cargo test -p cabinet-usecases --test preview_original_asset_deletion_tests` — expected unresolved usecase. GREEN same target 3/3 PASS; adjacent `asset_detail_unlink_tests` 6/6 PASS; rustfmt PASS.
- 문서: `crates/cabinet-usecases/src/source.md`에 usecase/test boundary를 추가했다.
- 위험/다음: preview는 authorization이 아니다. destructive command는 shared claim 아래 asset version과 current references를 다시 검사해야 한다.
