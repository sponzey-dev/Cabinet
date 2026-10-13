# 작업 039: asset-search work의 기존64KiB 저장·읽기 크기 일치
Status: Completed

## 목표
- [x] Phase1/A1: 기존 reader의 파일별64KiB(65,536bytes)를 enqueue/replace producer도 지킨다. 한도 초과 입력은 파일명·large codec 할당과 publication 전에 CorruptedRecord로 실패하고 기존 bytes를 보존한다.
- 인수 기준: valid Domain 입력의 oversized enqueue와 같은 identity의 state/attempt 증가 replace를 실제 저장소에서 검증한다. 직전/정확/초과·Unicode·모든 state/attempt/change kind codec parity, healthy replay/restart·namespace를 검증한다. 기존 reader 한도를1MiB로 확대하지 않는다.

## 범위
- DurableAssetSearchProjectionWorkRepository의 private codec/preflight와 직접 repository/unit/관련 유스케이스·Native import/projection/Assets/backup 소비자.
- 기존64KiB reader·typed error·state guard·idempotence·namespace·Root/workspace admission은 유지한다. Domain/port/schema/DTO/UI/문서·첨부 원본·캐시 크기 정책을 변경하지 않는다.
- Recovery1MiB/task037와 문서 projection1MiB/task038을 다시 개발하지 않는다. Unlink durability와 최신 전체A1 gate는 독립 잔여 감사다.

## 검증
- [x] RED: oversized valid producer publication과 near-limit same-key state growth overwrite를 actual filesystem으로 확인한다.
- [x] GREEN/REVIEW: actual codec envelope+workspace hex checked-size; 직전/정확/초과·Unicode·bytes 보존·reopen/replay/namespace.
- [x] 직접 소비자와 Native 회귀·source 일치·기존 성능 기준.

## 결과
- 기존 source의 reader는 metadata.len과take(65,537)를 사용해65,536bytes를 제한한다. write_work는 무제한encode_work를 atomic publication하며 enqueue/replace에 producer 크기 검사도 없다. 실제 RED 전까지 결함 확정으로 표시하지 않는다.
- RED86603 terminal exit101/기존 reader1PASS·새2FAIL/4filtered: oversized valid enqueue가 성공하고 leaf가1→2로 증가했다(None,2). Same-key state/attempt 증가 replace도 성공해 near-limit 기존 bytes를 덮어썼다(None,false). 기존 oversized reader 검사는 그대로 PASS다. 새 테스트만 제외한 기존5개 baseline을 실행하며 production 크기 동작은 아직 변경하지 않았다.
- 기존 baseline은 terminal exit0/5PASS/2filtered다. 이후 codec의 workspace 주입 helper만 추출하고 같은5개 baseline43280을 재실행했다. 저장 형식/checksum과 size 동작은 아직 변경하지 않았다. Producer preflight는 Tidy 검증 뒤 별도로 적용한다.
- Tidy43280 terminal exit0/5PASS/2filtered로 동작 보존을 확인했다. 이후 enqueue/replace의 namespace/path 생성 전에 actual bounded codec envelope+workspace UTF8 hex checked-size를 적용했다. Reader의 기존65,536 상한은 같은 상수로만 통일하고 error/상태/읽기 동작을 변경하지 않았다. 집중7개를 재실행하며 경계 unit/실제 소비자 검증 전 완료하지 않는다.
- 다음: 독립 task040의 association unlink durability/재시도와 잔여 inventory·최신 전체A1 gate를 마감한다. 후속 삭제 runtime/Assets/최신 앱 인증은 미완료다.
- GREEN86146 terminal exit0/7PASS/0filtered: actualRED2개를 포함해 저장소 검증이 통과했다. 다음은 실제 producer 직전/정확/초과·codec parity·Unicode/reopen 및 관련 Native 소비자다. 이7PASS를 task/전체A1 완료로 확대하지 않는다.
- 경계81569 terminal exit0: codec unit2PASS/114filtered와 직접 work9/recovery9PASS/ignored·filtered0. Actual Unicode producer65,535/65,536 bytes와 추가1 UTF8 byte로 한도 초과, Ready 전환/동일 expected state 재시도 conflict/reopen, valid checksum65,535/65,536/65,537 기존 기록의 get/list/replay/replace 및 bytes 보존을 확인했다. 모든 state/attempt0·1·10·u32MAX/upsert·delete와 actual encode/decode·checked-size가 일치한다.
- 소비자: direct80226 terminal exit0; Native96642 관련7 suites 실행 중. 로그 `/tmp/cabinet-asset-work-byte-envelope-direct.log`, `/tmp/cabinet-asset-work-byte-envelope-native.log`. Native는 기존 serial/warmup20/sample200 조건을 유지하고 `--nocapture`로 실제 성능 수치를 기록한다. Source 시작 grouped hashes: Core52cbf01c69fb6796db7c863a06c4509f3e4f0aee66ad6f9e0c789e0cf3f0ed9b / Adaptersfef7825ef6829090e888d304b923cda3c543c4d92b07316e0d9e65f6808a105e / Native2b0a5b40499566124e6f066c161d33212698dd6c5dab2ea3b72c1047e283a4ae. Manifests는fa146d4d/73e5f339/9710b8d0를 유지한다. 종료 전 완료로 표시하지 않는다.
- Review: 이번 production 변경은 asset-search work의 private codec/checked size와 두 producer preflight, 기존 reader 숫자의 공유 상수화뿐이다. 파일명/codec/schema/Domain/port/UI/config/log 및 reader의 기존 오류 의미는 바꾸지 않았다. 기존 dirty 변경·target/debug를 유지하고 새 빌드 경로/Docker/사용자 데이터 삭제는 없다. `git diff --check`와 변경 영역 review에서 새 문제 없음.
- Direct80226의 실제 결과는28PASS/4summaries/ignored·filtered0다. 명령: `cargo test -p cabinet-usecases --locked --offline --test asset_search_projection_worker_tests --test asset_search_projection_recovery_tests --test import_asset_operation_tests --test asset_detail_unlink_tests -- --test-threads=1`. Worker6/recovery8/import8/detail6 모두 PASS다.
- Native96642 terminal exit0/129PASS/7summaries/ignored·filtered0: import28/backup5/recovery6/Assets17/attachment17/projection38/QuickCapture18. 명령: `cargo test -p cabinet-desktop-shell --locked --offline --test asset_import_operation_runtime_tests --test projection_runtime_tests --test document_assets_runtime_tests --test document_attachment_mutation_runtime_tests --test backup_operation_runtime_tests --test backup_recovery_runtime_tests --test quick_capture_runtime_tests -- --test-threads=1 --nocapture`. 위 Native 로그가 종료 근거다. 기존 debug/serial20 warmup/200 samples에서 p95274ms≤300, windows283/266/253/248/271ms·max879ms다. 이전 FAIL을 보존하며 이 PASS로 host 안정성/과거 실패 원인/전체제품 인증을 주장하지 않는다.
- 검증 전후 Core/Adapters/Native grouped SHA256와3 manifests가 시작 identity와 일치한다. `git diff --check` PASS. 기존 target/debug 재사용과 각 테스트의 own-root cleanup을 유지했다. 이 완료는 asset-search work64KiB 계약에 한정하며 전체 Phase1 gate나 삭제 활성화 근거가 아니다.
