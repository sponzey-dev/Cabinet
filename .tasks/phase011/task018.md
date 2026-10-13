# 작업 018: Backup Catalog Manifest Summary Contract Alignment
Status: Completed

## 목표와 범위
- [x] backup catalog usecase가 canonical 9-class manifest를 summary entry count로 반영함을 검증한다.
- [x] focused backup catalog regression을 통과시킨다.
- 제외: backup schema 변경, catalog pagination/port 구현 변경, P3 transport work

## 방법 선택
- 현재 순간: workspace gate가 `BackupDataClass::ALL`에서 생성한 schema-v2 manifest(9 entries)를 old 8-entry summary assertion과 비교해 실패한다.
- 대상 언어·실행 단위: Rust usecase backup catalog contract test
- 지배적 위험: schema-v1 legacy 8-class compatibility와 current schema-v2 canonical count를 혼동하는 것
- 선택한 방법론·패턴: existing failing contract characterization, current `ALL` source-derived expected count, focused regression
- 검증 근거·종료 기준: current manifest fixture의 summary entry count가 `BackupDataClass::ALL.len()`과 일치하고 legacy-specific test에는 영향을 주지 않는다.

## 검증
- [x] RED: workspace gate에서 8-entry assertion failure 재현됨
- [x] GREEN: `BackupDataClass::ALL.len()` expectation으로 수정 후 focused test 통과
- [x] REVIEW: current schema-v2 fixture는 `ALL`, legacy package ordering test는 timestamp behavior만 검증함을 확인

## 결과
- 변경: current backup catalog summary expectation을 `BackupDataClass::ALL.len()`로 source-derived 정렬
- 테스트: `cargo test -p cabinet-usecases --test backup_catalog_tests --locked --offline` -> PASS (4)
- 문서: Not required — production schema/경계 변경 없음
- 위험/다음: full workspace gate를 current source에서 재실행한다.
