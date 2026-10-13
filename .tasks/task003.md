# 작업 003: Import operation 저장 경로 보호
Status: Completed

## 목표
- [x] Phase 1B/A1: import operation의 root/부모/record가 redirected 또는 비정상 타입이면 create/get/replace/list가 typed error로 실패하고 foreign bytes와 기존 record를 변경하지 않는다. Redirected empty directory를 정상 빈 목록이나 missing operation으로 표시하지 않는다.
- 인수 기준: 같은 Mac 격리 synthetic의 root·부모·leaf symlink/leaf directory를 입력한다. 모든 관련 호출의 CorruptedRecord와 bytes/namespace 보존이 PASS 조건이다. 정상 missing/first initialization, schema1/2, CAS/restart 및 active limit 계약은 유지한다.

## 범위
- DurableAssetImportOperationRepository의 common read/write 및 discovery에 기존 local_reference_snapshot_io directory validator와 regular leaf preflight를 재사용한다.
- 예상 파일: 해당 adapter/test/source index, 직접 Native import runtime 소비자와 task/state. Native의 caller-owned Root→Doc/live operation reload는 변경하지 않는다.
- 제외: bounded records/discovery pagination, directory sync/readback, document journal, 성능 최적화, 삭제 활성화, port/schema/config/log 변경.

## 검증
- [x] RED: root create, record read, redirected missing/empty discovery와 비정상 leaf의 실제 실패.
- [x] GREEN: plain namespace 최소 구현과 typed error 매핑. Store10 PASS, 이후 추가 assertions를 포함한 최종 재검증 중.
- [x] REVIEW: missing/error 구분, no-write, 기존 caller admission/계층, 정상 first-run/CAS/schema 계약. 모든 production read/write/list는 검증을 통과해야 raw I/O에 도달하며 root empty를 I/O 전에 거부한다.
- [x] 회귀: adapter10 PASS와 Native import28 PASS, 전체 대상 ignored·filtered0. 이전 전체 제품 결과로 확대하지 않는다.

## 결과
- RED43264 exit101, `/tmp/cabinet-import-namespace-red.log`: 정상6 PASS/4 FAIL/ignored·filtered0. Symlink root create=Created, symlink record get=Some, redirected missing get=None, directory leaf=StorageUnavailable로 기존 동작이 기준을 위반했다.
- 최소 구현: adapter 내부 common directory/regular file preflight와 root empty guard. Create의 exists()를 검증된 read 결과로 대체해 dangling symlink를 missing으로 오인하지 않는다. Schema/port/expected-state/active-limit/caller Root→Doc 계약, bounded/durable I/O는 변경하지 않았다.
- GREEN43717 exit0/10 PASS/ignored·filtered0 (`/tmp/cabinet-import-namespace-green.log`). 추가 create/replace/list no-effect assertions를 포함한 Store53656과 Native import14801 실행 중, 기존 Debug target 재사용. Latest whole adapter gate는 아직 미실행이며 task001의611 PASS로 대체하지 않는다.
- 최종 Store53656 exit0/10 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-import-namespace-final-store.log`)와 Native14801 exit0/28 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-import-namespace-native.log`). Normal first initialization, duplicate create, CAS/restart, schema1/2 및 Native startup/cancel/status/공유 참조/소유권 회귀 PASS. Adapter SHA256 `306ec557d2196d55f067b91c75731f7a4c33a1a9d433eb13b6376b2391c2c09f`, test `759cfc522bc8547058616905561dce0af56cfcd454392791c6ed4d1d5a85771c`; Native libf97baed6/import test9e5f27da 변경 없음. 전체 관련 raw I/O는 plain namespace preflight 뒤에 있고 diff-check PASS, 신규 설정/로그/port 없음. 기존 dirty 변경 보존 및 Debug target 재사용, 신규 Docker/배포 자원 없음.
- 판정: import namespace 부분 PASS. Root/parent/leaf redirect와 leaf directory의 typed corruption/no-effect, 정상 missing/first-run 계약을 직접 판정했다. Record 크기/discovery bounds·directory sync/readback·전체 writer gate는 NOT RUN/미완료로 유지한다.
- 다음: document operation journal의 동일 namespace gap을 독립 task에서 실제 RED로 확인한다.
