# 작업 003: 현재 첨부 참조 조회 Port 계약
Status: Completed

## 목표와 범위
- [x] deletion policy가 쓸 complete current Document + Canvas reference count reader Port를 정의한다.
- [x] current Document/Canvas authority를 포함하고 history를 제외하며, 불완전·손상·limit·storage 실패를 typed error로 fail-closed 한다.
- 제외: reader adapter 구현, mutation claim, deletion usecase와 어떤 저장 변경.

## 방법 선택
- 대상: `cabinet-ports`의 독립 Port 및 contract test.
- 위험: bounded/stale association projection이나 catalog 결과를 complete snapshot으로 가장해 false zero를 내는 것.
- TDD: 부재한 API contract를 import하는 테스트부터 작성하고 최소 Port/error type으로 통과시킨다.
- 종료: current authority, archived Canvas 포함, history 제외, incomplete/error mapping이 문서화되고 error code가 안정적으로 테스트된다.

## 검증
- [x] RED: 새 Port/error import test가 미정의 module/type으로 실패.
- [x] GREEN: focused Port contract tests PASS.
- [x] DOCS: ports `source.md`, state/context, 이 task 갱신.
- [x] REVIEW: API에 concrete storage/framework 타입이 없고 query error는 reference-free로 취급되지 않는다.

## 결과
- 변경: `CurrentAssetReferenceReader`와 fail-closed typed error contract를 추가했다. 성공 시 current Document attachment와 archived 포함 current Canvas record를 읽고 history를 제외한다. Destructive caller는 shared workspace mutation claim을 보유해야 한다.
- 테스트: RED `cargo test -p cabinet-ports --test current_asset_reference_reader_contract_tests` — expected unresolved module. GREEN same target 2/2 PASS. `current_document_attachment_projection_contract_tests` 2/2, `canvas_repository_contract_tests` 3/3 PASS. New files rustfmt PASS.
- 문서: `crates/cabinet-ports/src/source.md`, plan Phase 1 contract, state/context 동기화.
- 위험/다음: 실제 Document projection·Canvas current record를 결합하는 reader와 common mutation claim은 Phase 3 adapter work다. Phase 2에서는 fake ports로 no-write/error state를 먼저 검증한다.
