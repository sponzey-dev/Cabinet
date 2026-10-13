# 작업 005: Import operation record의 exact identity 검증
Status: Completed

## 목표
- [x] Phase 1B/A1: 유효한 checksum/schema를 가진 다른 operation record가 요청 ID의 파일에 있으면 get/create/replace/list_active가 CorruptedRecord로 실패하고 어떤 record도 덮어쓰지 않는다.
- 인수 기준: 두 정상 operation을 작성한 뒤 첫 파일 bytes를 둘째 파일로 바꾼 synthetic fixture. 잘못된 identity를 현재 operation이나 recovery 후보로 반환하지 않고 두 파일을 보존하면 PASS. 정상 duplicate/CAS/active limit/schema1/2와 Native import startup/status/cancel 회귀 유지.

## 범위
- DurableAssetImportOperationRepository의 common read decoder 이후 expected filename identity를 비교한다. 예상 파일은 같은 adapter/test/source index와 직접 Native import 소비자다.
- 제외: bounded record/discovery, directory sync/readback, document journal, 성능 최적화, public port/schema/config/log, 삭제 활성화.

## 검증
- [x] RED: 잘못된 operation이 요청 get과 discovery에서 반환되는 실제 실패.
- [x] GREEN: 같은 adapter의 exact record-path 검증, 기존 typed corruption 사용.
- [x] REVIEW: caller-owned admission 및 filename encoding/schema 호환 유지, write 없음. 정상 legacy schema1 filename과 unknown schema/checksum 분류를 보존한다.
- [x] 회귀: adapter12와 Native import28 PASS, terminal/source identity 대조.

## 결과
- RED24149 exit101/0 PASS/2 FAIL/10 filtered (`/tmp/cabinet-import-identity-red.log`): get(import-second)는 import-first를 반환했고 discovery는 import-first를 두 번 반환했다. 유효한 checksum/schema라도 expected file identity와 다르면 거부해야 한다.
- 최소 구현: common read decoder 뒤 operation ID로 계산한 canonical record path와 읽은 path를 exact 비교한다. 기존 CorruptedRecord 사용, public 포트/schema/Root→Doc/limit 정책 변경 없음. 모든 get/create/replace와 읽은 discovery 후보가 같은 helper를 거친다.
- 다음: 전체 Store와 Native import 회귀를 확인한다. Bounded advisory listing이 아직 읽지 않은 다음 page까지 인증한다고 주장하지 않는다.
- Store3888 exit0/12 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-import-identity-green.log`), source SHA256 `e9ad846c27f53ced1321c8a4cf0c602b810ff3dadef9c769377a4d118cd9d3b6`, test `45b3e7face93343951632d824c20011e6a090c5481808ba64ff931b45a32f7f7`. Native import62470(`/tmp/cabinet-import-identity-native.log`) 실행 중. 기존 Native28/232는 이 추가 identity guard 전 결과로 유지한다.
- 최종 Native62470 exit0/28 PASS/ignored·filtered0/warnings0. Sourcee9ad846c와 Native libf97baed6 일치. Wrong-operation get/discovery는 typed corruption, create/replace는 no-write; 정상 CAS/restart/status/cancel/startup PASS. Diff-check PASS, 기존 Debug target 재사용, 실사용 profile/신규 서비스 접근 없음. Scoped identity gate만 완료하며 bounded/durable I/O와 전체 Phase1 미완료.
