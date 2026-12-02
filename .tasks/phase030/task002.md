# 작업 002: CaptureNoteStore redirected namespace 거부
Status: Completed

## 목표
- [x] plan Phase 1B/A1: Capture/Inbox 저장 경로가 심볼릭 링크 또는 비정상 타입이면 typed error로 실패하고 다른 경로의 bytes를 읽거나 변경하지 않는다.

## 범위
- LocalCaptureNoteStore의 공통 read/write와 Inbox scan·삭제 경계에 root→parent→regular leaf 검증을 둔다. 기존 local_reference_snapshot_io의 plain path 검증을 재사용하고 포트별 기존 오류로 매핑한다.
- 예상 파일: local_capture_note_store.rs, local_capture_note_store_tests.rs, 직접 Native Inbox/QuickCapture/document deletion 소비자와 task/state/source index.
- 제외: bounded I/O·directory sync/readback 독립 보완, import/document journal, 성능 최적화, 삭제 action, public API/schema/설정 변경, 자동 commit.

## 검증
- [x] RED: redirected root/record/Inbox deletion3와 cached empty Inbox1의 실제 실패 확인. Foreign namespace는 격리 synthetic이다.
- [x] GREEN: 같은 adapter의 최소 plain path 검증. 정상 최초 초기화와 기존 root/Doc admission 계약은 유지한다.
- [x] REVIEW: 기존 path helper/mapper, foreign namespace no-write, 삭제·scan hidden I/O와 직접 소비자 확인. Namespace guard는 모든 공통 read/write/remove 및 cached query 전 실행된다.
- [x] 회귀: CaptureNoteStore18 PASS 및 Native5 suites54 PASS. 성능 실패/단독/재검증 결과를 모두 보존하며 안정성 보완은 Phase 1C로 유지한다.

## 결과
- 실제 RED73809 exit101: redirected root claim은 Claimed, redirected journal은 Existing, redirected Inbox deletion은 Deleted로 성공했다. 0 PASS/3 FAIL/ignored0/12 filtered (`/tmp/cabinet-capture-namespace-red.log`)。UUID 격리 fixture는 RAII cleanup이며 실제 profile은 사용하지 않았다.
- 최소 구현: 기존 directory validator와 regular non-symlink leaf 검사로 common read/write/remove와 Inbox discovery를 보호한다. 최초 없는 정상 namespace는 허용하고 비정상 경로는 기존 port별 corruption/storage error로 매핑한다. Public schema/port/config/Root admission은 유지한다.
- Focused19326 exit0/3 PASS/12 filtered (`/tmp/cabinet-capture-namespace-green.log`)。추가 actual RED3234 exit101/1 FAIL/15 filtered (`/tmp/cabinet-capture-cached-namespace-red.log`): cached empty index에서 redirected Inbox query가 빈 page를 반환했다. Query 전 source directory 검증을 추가했다.
- 확장 회귀: redirected root의 write-only draft save/discard도 corruption; redirected Inbox index에서 metadata update/deletion이 metadata/index/foreign bytes를 보존한다. 전체 Store suite를 실행한 뒤 직접 Native consumers를 확인한다.
- Store55543 terminal exit0/**17 PASS**, failed·ignored·filtered0/warnings0 (`/tmp/cabinet-capture-namespace-full-store.log`)。Store SHA256 `1e13491cd1f111ce0eb3c86eee8426971fcc951d08ae7abd71b0c43f6fecc8d0`; test `2c8867e0a1163bba85e00c4d1a66c2efe0a3001c2362c34b17763a2762a9c076`. 기존10k query/delete 성능 사례도 이 Store suite 범위에서 PASS이며 durable capture300ms 결과와는 다르다.
- 최신 Native 직접 소비자22345(`/tmp/cabinet-capture-namespace-native-consumers.log`): Inbox/QuickCapture/document mutation/Backup operation·recovery 전체5 suites, test-threads1/nocapture, 이번에는 QuickCapture 성능도 제외 없이 실행한다. 기존303ms 실패는 종료 결과 전까지 미해소로 유지한다. 기존611 전체 adapter는 이전 Store source 결과로 보존한다.
- Native22345 terminal exit101: **53 PASS/1 FAIL**, 5 summaries, ignored·filtered0/warnings0。Backup5+6/document mutation17/Inbox10/QuickCapture 기능15 PASS; durable capture p95 **856ms**(warmup20/sample200/debug/serial) 실패다. Store1e13491c/Nativef97baed6/Capture teste320d369 일치. 이전303ms 대비 상승의 원인은 미확정이며 source 변경 또는 host 부하라고 단정하지 않는다. 전체 명령은 FAIL로 유지한다. 단독 동일조건 측정·stack 진단 후 인과와 다음 보완을 판정할 때까지 task002를 완료하지 않는다.
- 단독 진단32216 exit0/1 PASS/15 filtered: **p95 278ms**, 동일 source/warmup20/sample200/debug/serial (`/tmp/cabinet-capture-namespace-p95-diagnostic.log`)。Sample95029 exit0, `/tmp/cabinet-capture-namespace-p95-sample.txt`: worker3741 samples 중 top `__fcntl`3064(~81.9%), File::sync_all 경로가 주된 대기다. 이5초 구간만으로 전체856ms 원인이나 새 path validation의 인과를 확정하지 않는다. 단독 PASS를 이전 전체 FAIL 대신 사용하지 않고 같은5 suites를 `/tmp/cabinet-capture-namespace-native-recheck.log`에서 한 번 재검증한다. 이전303/856 실패 로그를 보존하며 기준·표본·안전성은 변경하지 않는다.
- Review: 모든 raw remove는 common plain-file helper로, read/write는 root/parent/leaf 검증으로 수렴하며 scan도 directory 검증을 수행한다. 기존 port/schema/Domain/Native config·admission·Product Log 변경 없음; missing 정상 namespace는 최초 자동 초기화를 유지한다. Source index의 atomic replacement를 전체 durability 완료로 읽을 수 있는 설명을 정정했다. 변경은 같은 Store/직접 tests/index/task에 한정되며 unrelated dirty 변경은 보존했다. `git diff --check` PASS. Test fixture는 UUID temp container 전체를 RAII로 정리하며 foreign 경로도 그 container 안이다.
- 재검증35051 terminal exit0: 동일 Native5 suites **54 PASS**, failed·ignored·filtered0, p95 **292ms**(warmup20/sample200/debug/serial), `/tmp/cabinet-capture-namespace-native-recheck.log`. 전체856ms FAIL와 단독278ms PASS도 보존한다. 이 재검증은 성능 변동 원인 해결이나 Phase 1 전체 완료를 의미하지 않는다.
- 재검증의 Store/test/Native/QuickCapture source SHA256은 위 기록과 일치함을 확인했다. 다음: review와 source index를 대조해 dedicated Capture/Inbox namespace task를 마감한다. 독립 bounded/durable I/O·import/document journal·성능 변동·전체 gate와 삭제 기능은 후속 작업으로 유지한다.
- 위험: plain path 검증은 bounded/durable I/O를 증명하지 않는다. Phase 1 gate와 deletion action은 계속 미완료/비활성이다.
- 최종 판정: A1의 경로 보호 부분 PASS. 비정상 leaf(파일 대신 sentinel directory) no-effect 회귀를 추가한 Store43471 exit0/18 PASS/ignored·filtered0 (`/tmp/cabinet-capture-namespace-final-store.log`), test SHA256 `9bf94157502bb1f358566549a7f8713d3ce74a85148b9cb2cdf0c06aa92d6335`. Production source1e13491c는 Native54 실행과 동일하다. 새 테스트는 production 변경 없이 기존 helper를 검증한다. Review/diff-check PASS; 신규 binary 경로·Docker 자원 없음, 기존 Debug target 재사용. 이전 성능 FAIL 원인 해결을 주장하지 않고 독립 Phase 1C로 넘긴다.
