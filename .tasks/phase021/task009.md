# 작업 009: asset Search projection exact-readback Port
Status: Completed

## 목표와 범위
- [x] asset ID에 대한 exact projection-presence read Port를 정의한다.
- [x] `false`는 성공한 complete read에서만 나오며 unavailable/corrupt index는 typed error로 남는다.
- 제외: index adapter, Search engine, deletion command and UI.

## 방법 선택
- 대상: existing asset Search port module and focused contract test.
- 위험: text search miss를 projection deletion 성공으로 오인하는 것.
- TDD: missing exact-presence contract를 테스트 먼저 추가하고 기존 typed `AssetSearchError`를 재사용한다.
- 종료: command가 broad/text search 없이 exact asset identity readback을 요구할 수 있다.

## 검증
- [x] RED: test fails because presence reader contract is absent.
- [x] GREEN: present/absent/error contract test PASS.
- [x] REVIEW: false is not returned for storage/corruption failure and no index implementation leaks through.
- [x] DOCS: ports `source.md`, state/context, this task.

## 결과
- 변경: `AssetSearchProjectionPresenceReader`를 추가했다. Exact asset ID query의 `Ok(false)`만 complete absence이며 storage/corrupt failures remain errors.
- 테스트: RED `cargo test -p cabinet-ports --test asset_search_projection_presence_contract_tests` — expected missing trait. GREEN same target 1/1; projection-work repository contract 1/1; rustfmt PASS.
- 문서: ports source index distinguishes exact projection readback from text-search miss.
- 위험/다음: Phase 2 command는 object/catalog/Search deletion 뒤 이 exact reader로 absence를 검증해야 한다.
