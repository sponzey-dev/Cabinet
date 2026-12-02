# 작업 031: asset search recovery intent의 비리디렉션 경계
Status: Completed

## 목표
- [x] Phase1/A1: post-commit asset 검색 복구 intent는 owned operations/asset-search-recovery directory와 plain record에서만 읽고 쓰며 redirect는 CorruptedRecord/no-write, dangling redirect를 빈 복구 상태로 반환하지 않는다.
- 인수 기준: 실제 repository record/list_pending/complete에서 root/operations/records/leaf redirect 차단, 외부 fixture bytes와 link 보존. 정상 record/replay/restart/complete 유지.

## 범위
- durable_asset_search_projection_recovery_repository.rs와 직접 tests/source index. Native import post-commit recovery 소비자 및 projection 회귀.
- 제외: record 크기 정책, 전체 directory buffer/fairness, schema/key/API/Domain/상태 전이 변경. Durable publication/readback의 잔여 감사는 별도이며 namespace 검사만으로 완료 주장하지 않는다.

## 검증
- [x] RED: 실제 record 메서드가 redirected operations 경로에 외부 파일을 publication하는지 검출.
- [x] GREEN/REVIEW: directory/leaf/dangling no-write/false-empty와 기존 restart/idempotence/complete.
- [x] 직접 소비자 및 Native import/projection 영향 회귀, source 확인.

## 결과
- task030 직접20PASS/Native131PASS/p95264ms/source일치의 scoped 완료 승계; Phase1 전체 미완료.
- read-only: Native import composition root lib.rs:8439에 실제 등록, record/list_pending/complete는 현재 fs::read_to_string/read_dir/write_text_atomically 경로에 namespace/leaf 검사가 없다. 실제 RED 전 결함 확정 아님.
- RED95826 terminal exit101/0PASS1FAIL/1filtered: actual record가 redirected operations에 성공(result.err=None, expected CorruptedRecord). Source d28bf2097a6ef033de7e40670102fd011837e4235f7cc419894e91f4729ffec1/test26143e8e1d8e0f5ffbd1423cf9de6eae610fcfd053b3de8007f3e677355829d6.
- 최소 보완: 기존 app root부터 records_root까지 validate_directories; record/list/complete 적용, read_recovery는 plain leaf 확인 후 읽음. InvalidLimit/invalid complete 입력 검증 순서는 유지한다. 새 limit/schema/state/UI/설정 변화 없음.
- REVIEW: NOT RUN. root/operations/records/leaf의 valid/dangling redirect matrix에서 record/list/complete 오류와 foreign bytes/link 보존 검증 추가. 기존 target/debug와 격리 synthetic fixtures 사용; 사용자 데이터/환경/외부 서비스 변경 없음.
- GREEN98376 terminal exit0/8PASS/2summaries/0failed·ignored·measured·filtered: recovery3/work queue5. Command: cargo test -p cabinet-adapters --locked --offline --test durable_asset_search_projection_recovery_repository_tests --test durable_asset_search_projection_work_repository_tests -- --test-threads=1. Source63e03f6e2ddbe33661c88e546c9852d9635ba1dc17adc5689e1cc0990c500bcc/testf35acc14b709fda200a594b3040bc2047ea436c717cdb1e5f4666e4454b55b8c. Valid/dangling root/operations/records/leaf matrix의 실제3메서드 오류·foreign bytes/link 보존과 기존 restart/complete PASS. Non-directory 및 Native 소비자 검증은 남아 있다.
- REVIEW76317 terminal exit0/9PASS/2summaries/0failed·ignored·measured·filtered: recovery4/work queue5; non-directory root/operations/records와 directory leaf도 3메서드 no-write/bytes 보존 PASS. Current source63e03f6e/testfb613c22 일치; git diff --check PASS.
- UseCase17448 terminal exit0/32PASS/4summaries/0failed·ignored·measured·filtered: asset recovery8/worker6/import8/recover imports10. 기존 recovery checkpoint/replay/metadata 보존·post-commit projection 실패 처리 PASS. Artifact lock 대기 후 정상 실행 종료이며 hang이나 product failure로 분류하지 않는다.
- Native90441 실행 중: /tmp/cabinet-asset-search-recovery-namespace-native.log; asset_import_operation/document_assets/document_attachment_mutation/projection4suites serial/locked/offline/no-fail-fast/show-output. 시작 core+platformd514f799/adapter8c241145/Native1e989d72; code/test hash63e03f6e/fb613c22. Task030 QuickCapture gate는 과거 해당 source의 근거이며 이번4suites를 성능 인증으로 사용하지 않는다. 변경 후 전체 Phase1 성능/기능 gate는 남아 있다.
- Native90441 terminal exit0/99PASS/4summaries/0failed·ignored·measured·filtered: import28/Assets16/attachment17/projection38. 시작·종료 core+platformd514f799/adapter8c241145/Native1e989d72 일치. 직접9/UseCase32/Native99와 실제 namespace no-write 기준으로 해당 계약 scoped 완료. 전체 Phase1/삭제 runtime/Assets 원본 삭제/app 인수와 capacity/durability 잔여 감사는 미완료.
- 대기 진단75892 exit0: /tmp/cabinet-task031-rustc-wait.sample. 당시 rustc28793의 compiler thread는 proc macro dynamic loading의 dyld mapSegments→fcntl stack에 머물렀다. 이후 같은 Native 빌드가4m50s에 종료하고4suites가 모두 통과했다. 테스트 교착 또는 OS 검증이 유일한 지연 원인이라고 단정하지 않는다. 빌드/테스트 재시작·foreign process 종료·OS 보안 변경 없음; 진단 sample도 정상 종료했다. 기존 target/debug 재사용, 새 바이너리 경로/컨테이너/볼륨 생성 없음.
