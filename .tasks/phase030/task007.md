# 작업 007: Import operation record의 bounded I/O
Status: Completed

## 목표
- [x] Phase 1B/A1: import operation record를 제한 없이 read_to_string/deserialize하지 않는다. 저장소 record budget 초과는 기존 CorruptedRecord로 실패하고 create/replace가 읽을 수 없는 대형 record를 새로 publish하지 않는다.
- 인수 기준: same-Mac synthetic의 checksum/schema가 유효한 대형 legacy record에서 get/list/create/replace가 corruption/no-write; 정상 schema1/2·UUID급 식별자·16KiB 경계 이내 record는 기존 계약을 유지한다. read는 metadata와 실제 read max+1을 모두 검사한다.

## 범위
- 같은 operation-journal family의 durable_asset_original_deletion_operation_repository에 이미 사용된 16KiB 저장소 record budget을 import에도 사용한다. 이는 domain ID 규칙/문서 본문/첨부 bytes 제한이나 새 성능 기준이 아니다. 큰 legacy record는 삭제·잘라쓰기·자동 변환 없이 typed error로 보존한다.
- DurableAssetImportOperationRepository의 common read/write와 직접 tests/index 및 Native import 소비자. 기존 bounded regular-file reader를 재사용한다.
- 제외: discovery pagination/count budget, directory sync/readback, 다른 journal/Capture, public port/schema/config/log, 삭제 활성화.

## 검증
- [x] RED: 유효한 budget 초과 record read와 새 oversize record publication 실제 성공을 실패 테스트로 검출.
- [x] GREEN: bounded file reader + 동일 publication budget, 기존 error 매핑. Store14 PASS; 추가 정확 경계 검증 중.
- [x] REVIEW: 기존 helper는 metadata 한도와 take(max+1)/실제 길이/UTF8을 검사한다. Envelope 생성 전 hex identity 합산 overflow와 과대 allocation을 막고 최종 encoded bytes를 publication 전에 검사한다. Namespace/exact ID·expected state 유지.
- [x] 회귀: 전체 import adapter16와 Native import28 PASS; 경계 이내 schema1/2 restart/CAS/identity/namespace 회귀.

## 결과
- RED16391 exit101/0 PASS/2 FAIL/12 filtered (`/tmp/cabinet-import-record-budget-red.log`): 유효한 큰 legacy operation을 읽었고 새 큰 record도 Created로 publish했다.
- GREEN40413 exit0/14 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-import-record-budget-green.log`): common bounded read와 publication bound로 oversized create/replace/legacy mutation을 no-write 거부했다. 경계 schema1 exactly16KiB와 schema2 <=16KiB(최대1byte여유) 재시작 검증을 추가했다.
- 최종 Store/Native import는 `/tmp/cabinet-import-record-budget-final-store.log`, `/tmp/cabinet-import-record-budget-native.log`에 실행 중. 기존 Debug target 재사용. root/port/schema/domain ID/문서·첨부 크기/config/log는 변경하지 않았다. 한도 초과 기존 bytes는 그대로 보존한다.
- 다음: terminal/source identity 대조 후 판정. Discovery count/pagination과 directory durability는 미완료로 유지한다.
- 최종 Store57689 exit0/16 PASS/ignored·filtered0/warnings0: 유효한 schema1 exact16KiB와 schema2 최대1byte여유/reopen, oversized valid legacy/no-write create·replace, 기존namespace/identity/schema/CAS PASS. Source SHA256 `d276803f6dd58d04373f59fcb9455179559031d52423a46cd776d6ad40dd39c1`, test `873c78835e02528619a28f3f65f881b4d3164d35fa1342c58e84cb4d97574232`.
- Native97234 exit0/28 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-import-record-budget-native.log`). Source d276803f·Native libf97baed6 일치. 단일 record read/publication budget 부분 PASS, domain/port/schema/기본 실행 설정 유지. Diff-check PASS, 기존 Debug target/UUID 격리 fixture 재사용, 신규 자원·실사용 데이터 접근 없음. Directory durability와 discovery 전체 progress/capacity는 미완료다.
