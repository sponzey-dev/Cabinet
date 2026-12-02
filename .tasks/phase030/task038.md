# 작업 038: 문서 projection 큐의 승인된1MiB producer·reader 계약
Status: Completed

## 목표
- [x] Phase1/A1: document projection work 파일별1MiB를 enqueue/enqueue_batch/replace와 get/list_resumable에서 공유하고, 초과 입력·기록은 typed error와 원본 보존으로 실패한다.
- 인수 기준: valid checksum의1MiB 초과 existing record와 valid Domain oversized candidate가 false-success·partial publication·overwrite를 일으키지 않는다. 직전/정확/초과·UTF8 hex·timestamp/state/attempt·재시작·schema1/2/3 및 legacy path 호환성을 검사한다. Batch 전체 preflight로 뒤 입력의 초과가 앞 입력을 publish하지 않아야 한다.

## 범위
- DurableProjectionWorkRepository와 직접 repository/unit/Native projection·authoring·QuickCapture 소비자. Task020의 batch directory sync/readback, Task030~032 namespace, actual state/identity/legacy migration 계약을 보존한다.
- Producer는 identity filepath/large codec allocation 전에 checked 실제 encoded size를 검사한다. Reader는 initial NotFound와 observed missing StorageUnavailable을 구분한다. 기존 sync/readback·claim·300ms 조건을 완화하지 않는다.
- 제외: asset-search work의 기존64KiB, recovery의 완료된1MiB, unlink durability, Domain/port/DTO/schema 변경, 신규 API/UI/원본 용량·문서 수 정책.

## 검증
- [x] RED: actual filesystem에서 oversized valid existing get/list/enqueue/replace와 producer single/batch를 재현한다.
- [x] GREEN/REVIEW: bounded read·checked producer/batch preflight, 경계/Unicode/codec parity/legacy/restart·bytes 보존.
- [x] 직접 계약과 실제 Native 소비자 회귀·source 일치·기존 QuickCapture p95≤300ms.

## 결과
- 승인 근거: plan 제어 기록1MiB 정책. Source는 plain namespace/leaf를 검증하지만 read_work가 fs::read_to_string을 사용하고 encode_work publication에는 크기 preflight가 없다. 파일명은 고정 checksum이므로 큰 workspace/document/version의 Domain 입력을 유효하게 재현할 수 있다. 실제 RED 전까지 결함 확정으로 표시하지 않는다.
- RED68720 terminal exit101/0PASS2FAIL/10filtered: valid checksum1,048,577byte existing record의 get/list/replay/replace가 모두 성공했고 bytes가 변경됐다(None,None,None,None,false). Valid oversized single producer는 성공하고 leaf가1→2로 증가했다(None,2). Batch는 첫 single assertion에서 중단돼 아직 검증되지 않았으므로 두 경우의 결과를 모두 수집하도록 테스트를 정정하고 RED 재실행과 기존10개 baseline을 시작했다. Production은 아직 변경하지 않았다.
- RED57500 재검증은 실제2FAIL/10filtered로 종료했다. Single은(None,2,true), batch는(None,3,true)로 모두 초과 publication을 허용했다. Existing 초과 tuple도 동일하게 원본 변경을 재현했다. 이어진 동일 명령의 baseline은 기존10PASS/2filtered로 종료했으며 전체 shell exit0은 마지막 baseline 결과일 뿐 앞 RED의 성공을 뜻하지 않는다. Production codec의 세 hex ID 주입 helper만 동작 보존 추출하고 같은 baseline을 재실행한다. 크기/읽기 동작 변경은 아직 적용하지 않았다.
- Tidy79179 terminal exit0/기존10PASS/2filtered: codec 주입 helper 추출의 동작 보존을 확인했다. 이후 별도 기능 변경은 recovery와 같은 bounded helper와1MiB 상한을 사용하고, single/replace의 path 생성 전·batch 전체 I/O 전 actual codec envelope+세 UTF8 hex ID의 checked-size를 검사한다. Shared directory barrier·parallel join·readback·namespace·schema는 변경하지 않았다.
- GREEN45332 exit0/12PASS/0filtered로 실제 RED2개를 포함해 통과했다. 추가6531 terminal exit0/unit16PASS/98filtered(기존 batch sync/readback14 + 새 codec2)/repository14PASS/0filtered: schema1/2/3 × primary/legacy path ×1,048,575/1,048,576/1,048,577byte valid checksum, 같은 identity의 state/attempt 증가 초과 no-write, Unicode actual producer near/exact/reopen/replay, duplicate batch와 late oversized no-partial-publication을 검증했다. Codec parity는 모든 kind/change/state와 timestamp None/1/u64MAX, attempt0/1/10/u32MAX 및 세ID 각각의 near/exact/over에서 실제 encode/decode와 일치한다.
- 현재 소비자 회귀: usecase4 suites와 Native10 suites 실행 중. 로그 `/tmp/cabinet-document-projection-byte-envelope-direct.log`, `/tmp/cabinet-document-projection-byte-envelope-native.log`. 시작 grouped hashes: Core52cbf01c69fb6796db7c863a06c4509f3e4f0aee66ad6f9e0c789e0cf3f0ed9b / Adapters0084ed4db382a7278cc7b84e620ba23e68afe11de76a87e38ae7ed89c495cc31 / Native2b0a5b40499566124e6f066c161d33212698dd6c5dab2ea3b72c1047e283a4ae. Manifests는 기존fa146d4d/73e5f339/9710b8d0를 유지한다. 종료 전 완료로 표시하지 않는다.
- Direct65412 terminal exit0/18PASS/4summaries/ignored·filtered0: `cargo test -p cabinet-usecases --locked --offline --test enqueue_projection_work_tests --test projection_worker_tests --test reconcile_current_projections_tests --test reindex_current_projection_tests -- --test-threads=1`. Queue/worker/reconcile/reindex 유스케이스 계약의 직접 소비자 회귀다. Native8124는 같은 handle로 추적하며 import→backup operation→backup recovery 프로세스로 전진한 것을 확인했다. 외부 Cargo/clippy 프로세스를 건드리지 않았다.
- Review: 변경은 private codec/byte budget과 reader, single/batch/replace의 preflight 및 직접 테스트로 한정했다. 기존 sync/readback·parallel join·claims·schema·Domain/port/UI/config/log는 변경하지 않았다. 실제 codec의 bounded envelope와 checked UTF8 hex 길이로 계산하며 observed missing은 StorageUnavailable이다. `git diff --check`와 변경 파일의 TODO/FIXME/dbg/print 검색에서 새 문제 없음. 기존 dirty 변경을 보존했고 기존 target/debug를 재사용했다. 새 빌드 디렉터리·Docker·사용자 데이터 삭제는 없다.
- Native8124 terminal exit0/198PASS/10summaries/ignored·filtered0: import28/backup5/recovery6/Canvas16/attachment17/authoring41/mutation17/repair12/projection38/QuickCapture18. 명령: `cargo test -p cabinet-desktop-shell --locked --offline --test asset_import_operation_runtime_tests --test document_authoring_runtime_tests --test document_mutation_runtime_tests --test document_attachment_mutation_runtime_tests --test canvas_runtime_tests --test projection_runtime_tests --test projection_repair_operation_runtime_tests --test backup_operation_runtime_tests --test backup_recovery_runtime_tests --test quick_capture_runtime_tests -- --test-threads=1`. 위 Native 로그가 실제 종료 증거다. QuickCapture의 기존 debug/serial warmup20/sample200/p95≤300ms assertion PASS이며 성공 harness가 숫자는 캡처했으므로 임의 수치를 적지 않는다.
- 검증 전후 Core/Adapters/Native grouped SHA256와3 manifests가 위 시작 identity와 일치한다. `git diff --check` PASS. 기존 target/debug만 재사용했고 tests의 own-root cleanup을 유지했다. 과거 FAIL/미실행 전체A1 gate를 이 집중 PASS로 대체하지 않는다.
- 다음: 독립 task039에서 asset-search work의 기존64KiB producer parity를 검증한다. 전체 Phase1/unlink durability와 후속 삭제/Assets/최신 앱 인증은 미완료다.
