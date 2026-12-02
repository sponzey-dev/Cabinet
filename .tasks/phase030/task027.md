# 작업 027: Home 캐시의 승인된 크기 경계
Status: Completed

## 목표
- [x] Phase1B/A1: Home 캐시가64MiB(67,108,864bytes) 이하이면 완전하게 읽고 초과하면 명시적 typed error를 반환한다. Query와 authoritative mutation은 초과 캐시를 잘라 읽거나 empty로 처리하거나 덮어쓰지 않는다.
- 인수 기준: 상한-1/상한/상한+1 실제 파일 읽기 경계, 초과 query/mutation no-write, plain/redirect/corrupt 판정 유지, 기존101항목 보존과 query limit 분리, 명시적 유효 projection replacement 뒤 fresh reopen 복구. Document/asset/history 삭제 없음.

## 범위
- Home projection adapter의 기존 read/write 경계, 필요한 port 오류 코드와 직접 Home 소비자/테스트/source index만 변경한다. 기존 bounded text helper를 재사용한다. Runtime admission·저장 schema·환경/로그·UI/API는 유지한다.
- 원본 크기/문서 수를 제한하지 않는다. Inbox64MiB 정책은 후속 별도 작업이며 task026/fairness와 섞지 않는다. 오류만 반환하고 복구 성공을 추정하지 않는다.

## 검증
- [x] RED: 기존 unbounded Home 읽기가 승인된 상한+1을 크기 오류로 거부하지 않음을 실제 파일로 검출한다.
- [x] GREEN/REVIEW: 같은 파일의64MiB 정확 경계·초과 no-write·explicit replacement/reopen, malformed/redirect 및101항목 회귀.
- [x] 직접 Home port/usecase/adapter 소비자와 Native Home/authoring/QuickCapture 영향 회귀; 기존 warmup20/sample200/p95≤300ms 유지.

## 결과
- 선행: task026 직접159PASS/Native132PASS/source일치 scoped 완료. 현재 production load_projection은 plain path 검증 후 fs::read_to_string으로 전체 캐시를 읽는다. 승인된 정책 수치는 plan Risks가 소유한다.
- 변경 예정: local_workspace_home_projection.rs, workspace_home.rs(필요한 typed error), 직접 테스트와 실제 영향 소비자. 기존 read_bounded_text는 metadata size와 max+1 read를 함께 검사하므로 새 범용 I/O abstraction은 만들지 않는다.
- 최초 RED16272 exit101/0PASS1FAIL/94filtered: `/tmp/cabinet-home-cache-size-red.log`. Fixture의 backup/health 문자열이 기존 schema 대소문자와 달라 decode precondition에서 실패했으므로 행동RED로 인정하지 않는다. 기존 NeverCreated/Healthy 값으로 테스트 fixture만 수정했다. Production 변경 없음.
- 실제 behavior RED35285 실행 중: `/tmp/cabinet-home-cache-size-behavior-red.log`. 유효한 leading-zero numeric cache67,108,865bytes가 기준 초과이며 load/mutation의 typed error/no-write와 explicit replace/reopen을 판정한다. 실제 종료 전 결함/RED 완료를 확정하지 않는다.
- RED35285 terminal exit101/0PASS1FAIL/94filtered: `/tmp/cabinet-home-cache-size-behavior-red.log`. Decode precondition은 통과하고 실제 load가67,108,865bytes를 summary document_count1인 Ok로 반환해 지정 unwrap_err에서 실패했다. RED 당시 Home SHA a7e2fc5bbefc7f7f01d578bb92e5731dccab941a0d93b542bb68a8743be71fac.
- 최소 구현: Home port CacheLimitExceeded/stable code, 기존 read_bounded_text(metadata+max+1) 재사용과 plain path 검증 유지. Publication도 상한 초과 시 atomic write 전에 동일 오류를 반환해 새 unreadable cache를 만들지 않는다. Missing은 기존 healthy empty이며 corrupt/redirect/storage 오류와 구분한다. Schema/item count/Root→Doc/durability/환경/로그/원본 변경 없음.
- GREEN10617(lib+직접 Home projection/mutation) 실행 중: `/tmp/cabinet-home-cache-size-green.log`, Home a73db017f1cd8a6caec55263053662a19c7ec508293334a49fc8fe91d3863338 / port8a17d085703c0fe655426221184703d44d924efd461cbfb0843f6d705986a0aa. 같은 oversized valid fixture를 유지하며 load/mutation/publication no-write와64MiB/64MiB-1 정확 byte 읽기, 명시적 유효 replacement/reopen 검증을 추가했다. Terminal 전 PASS 아님.
- GREEN10617 terminal exit0/114PASS/3summaries/0failed·ignored·measured·filtered/warnings0(lib95/Home mutation4/projection15): `/tmp/cabinet-home-cache-size-green.log`. 실제64MiB-1/64MiB 읽기 성공, 상한+1 query/mutation/publication typed error와 기존 bytes 보존, 명시적 replace/fresh reopen PASS. 기존101항목/query분리·redirect/corruption 소비자도 통과했다. Product 전체 성능 또는 Phase1 완료 아님.
- Review 발견: GetWorkspaceHomeUsecase가 모든 port 오류를 ProjectionUnavailable로 합쳐 승인된 크기 오류가 사용자 경계에서 사라진다. 같은 요구의 직접 소비자이므로 최소 기존 error mapper까지 범위를 확장한다. Public API를 추가하지 않고 크기 오류만 구분하며 기존 실패/log event를 유지한다. Fake port CacheLimitExceeded를 주입해 stable usecase code/no-empty RED를 먼저 실행한다: `/tmp/cabinet-home-cache-usecase-red.log`.
- Usecase RED20720 terminal exit101/0PASS1FAIL/6filtered: `/tmp/cabinet-home-cache-usecase-red.log`, 실제 code가 workspace_home.projection_unavailable로 바뀌는 지정 assertion에서 실패했다. CacheLimitExceeded만 별도 GetWorkspaceHomeError/stable code로 보존하고 나머지 기존 오류 mapping과 workspace.home.failed log candidate를 유지하는 최소 보완 후 get/update Home usecase GREEN을 실행한다. Public method/input/output shape·Domain/UI/환경/로그 활성화 변경 없음.
- Usecase GREEN79563 terminal exit0/11PASS/2summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-home-cache-usecase-green.log` (get7/update4). Stable cache-limit error와 기존 일반 장애/log candidate 보존 PASS. Usecase eceb771477fffd2f246fc9e6ab212795a3c89bbcb5cf2eebdb4e7fb33d051652 / test f77d8341243bd58ab490462c2547a508a25dc26966cd46d796cc45e4b240a46f.
- Adapter REVIEW 실행 중: `/tmp/cabinet-home-cache-size-review.log`, 기존 lib+Home projection/mutation 소비자를 변경 usecase source와 다시 검증한다. 다음 Native5는 workspace_home/quick_capture/document_authoring/document_mutation/projection runtime을 serial로 실행하며 QuickCapture300ms 기준을 유지한다.
- REVIEW89112 terminal exit0/114PASS/3summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-home-cache-size-review.log`. Home a73db017/port8a17d085/usecaseeceb7714가 실행 source와 일치한다. 범위는 port/adapter/usecase/tests와3개 source index·주요5문서/plan/state에 한정했으며 unrelated dirty는 보존했다.
- Native89793 실행 중: `/tmp/cabinet-home-cache-size-native.log`, --locked --offline --no-fail-fast, workspace_home/quick_capture/document_authoring/document_mutation/projection5suites/--test-threads=1/--show-output. 기존 target/debug 재사용, warmup20/sample200/p95≤300ms 유지. 시작 core treeadfa22c4dddd6f39d0833b5d1a6934428f80d529cd8220c95f0a0d1f22488a50 / adapter335713530534768353db87756b616662c03132f1f2568fe7a585ea7dd4b52e2e / Nativef1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1 / Cargo.tomlfa146d4d / Native manifest9710b8d0 / lock73e5f339. Terminal 전 Native/성능 PASS 또는 task 완료 아님.
- Native89793 terminal exit101/E0004: `/tmp/cabinet-home-cache-size-native.log`. cabinet-platform/workspace_home_command.rs의 exhaustive mapper가 GetWorkspaceHomeError::CacheLimitExceeded를 처리하지 않아 테스트 실행 전 컴파일 실패했다. Native/성능 NOT RUN으로 남기며 이전 직접 PASS를 Native로 확대하지 않는다. 직접 소비자 mapper와 executor test까지 최소 범위를 확장하여 WORKSPACE_HOME_CACHE_LIMIT_EXCEEDED/nonretryable(단순 재조회로 복구 안 됨)/기존 log candidate를 전달한다. 새 command/API/UI/설정은 없다.
- Platform GREEN 실행 중: `/tmp/cabinet-home-cache-platform-green.log`, workspace_home_command_executor_tests; mapper compile 회귀와 typed error/no-empty/nonretryable를 검증한 뒤 Native를 변경-source 명령으로 재실행한다. 첫 실패 로그는 보존한다.
- Platform GREEN87588 terminal exit0/5PASS/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-home-cache-platform-green.log`. Mapper4559c684/testc7f66f9f 일치, compile 회귀와 safe typed error/nonretryable/log candidate PASS.
- Native67226 보완 source 재실행: `/tmp/cabinet-home-cache-size-native-mapper-fixed.log`, 첫 Native와 동일5suites/serial/표본/300ms/--no-fail-fast. 시작 core+platform treea7a13a1e938d5a64c2a4b9f87cb5ee3bfe25dae2723a888beddd86382e386bd4 / adapter335713530534768353db87756b616662c03132f1f2568fe7a585ea7dd4b52e2e / Nativef1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1 / root manifestfa146d4d / Native manifest9710b8d0 / lock73e5f339. 원인은 실제 compile missing match로 확인됐으므로 mapper 보완 후 새 gate이며 변화 없는 PASS 선택이 아니다. 첫 FAIL 로그를 보존한다.
- Native67226 terminal exit0/118PASS/5summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-home-cache-size-native-mapper-fixed.log`. Authoring41/mutation17/projection38/QuickCapture18/Home4. QuickCapture debug/serial warmup20/sample200 p95273ms≤300; windows273/260/265/244/287ms/max951. 시작·종료 core+platforma7a13a1e/adapter33571353/Nativef1cc53da 지문 일치. 최초 compile FAIL 및 과거335/307/732/333ms FAIL은 보존하며 host 안정성/전체Phase1 완료로 확대하지 않는다.
- 선언한64MiB-1/64MiB/64MiB+1 read boundary·no truncation/write·explicit replacement/reopen·end-to-end typed error와 직접/Native 성능 gate가 PASS이므로 Home 정책만 scoped 완료. 새 output directory/container/자동commit 없이 기존target/debug 재사용.
- 다음: Inbox 캐시64MiB 경계는 task028에서 별도 구현·검증한다.
