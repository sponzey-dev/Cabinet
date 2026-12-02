# 작업 009: Capture/Inbox 작은 record의 bounded I/O
Status: Completed

## 목표
- [x] Phase 1B/A1: Capture claim·lifecycle state·Inbox metadata의 단일 JSON record를 16KiB 안에서만 읽고 publish한다. 초과·invalid UTF8는 기존 typed CorruptedRecord, 기존 bytes/index는 보존한다.
- 인수 기준: 같은 Mac synthetic에서 exact16KiB 정상 읽기/reopen, +1 valid whitespace 거부, 큰 variable identity와 JSON escaping growth publication 거부. claim/create/CAS/load/query/delete가 oversized legacy record를 정상·missing으로 취급하거나 덮어쓰면 FAIL.

## 범위
- `local_capture_note_store.rs`의 작은 JournalFile/StateFile/MetadataFile read/write와 DTO 변환 전 private envelope budget 검사; 직접 store tests/source index.
- 16KiB는 기존 import/document/deletion journal과 같은 저장소 envelope budget이며 domain ID 또는 workspace 문서 개수 제한이 아니다. 큰 기존 bytes는 삭제·truncate·migration하지 않는다.
- 제외: private draft의 65,536 body bytes와 index의 10k+ entries는 이 작은 record budget에 넣지 않는다. 해당 family bounds, discovery progress와 directory sync/readback은 후속 작업이다. port/schema/config/log/authority와 삭제 활성화 변경 없음.

## 검증
- [x] RED: 유효 oversized legacy claim과 새 oversized journal publication의 성공을 실제 검출한다.
- [x] GREEN: 기존 bounded text helper(metadata + actual max+1 read), DTO clone 전 raw budget과 최종 escaped JSON budget; metadata publication 실패 전에 index invalidation 금지.
- [x] REVIEW: 정상 schema1·exact identity·namespace 유지, 기존 bytes/index no-write, draft/index에 작은 budget 누출 없음.
- [x] 회귀: store 전체와 Native QuickCapture/Inbox/import/document mutation·backup 직접 소비자. warmup20/sample200/p95≤300ms 유지.

## 결과
- 변경: journal/state/metadata 및 index rebuild의 metadata 읽기를 기존 metadata+max1 bounded helper로 분리했다. Variable workspace/facts/receipt를 DTO clone 전에 검사하고 escaped encoded length를 publish 전에 검사한다. Metadata encoded budget 실패는 path/index invalidation 이전 거부. Draft/index의 generic I/O·schema/port/config/log/authority와 atomic file sync는 유지한다.
- RED:80467 exit101/2 FAIL(기존 기록 성공과 새 oversized claim 성공); 유효 fixture 확장80644 exit101/5 FAIL/ignored0/18filtered (`/tmp/cabinet-capture-small-records-red-valid.log`). 최초47525의 control operation ID fixture 오류는 검증 제외. AtomicWriteOutcome 반환 타입/없는 revision initial의 compile-only 실행80934/3451은 테스트 근거에서 제외하고 수정했다.
- Rebuild RED57442 exit101/1 FAIL/27filtered (`/tmp/cabinet-capture-small-records-rebuild-red.log`): 과대 record query는 실패해도 index를 이미 publish했다. Metadata scan의 같은 bounded read로 보완했다.
- GREEN83206 exit0/7 PASS/18filtered (`/tmp/cabinet-capture-small-records-green-final.log`). Exact encoded publication/1byte growth·invalid UTF8/cached query 추가 후 Store66423 exit0/27 PASS. Review 후 Store3916 exit0/28 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-capture-small-records-reviewed-store.log`): 기존 namespace/CAS/reopen/10k Inbox 성능과 새 경계 포함. `git diff --check` PASS.
- Source SHA256`57d2e33a9eacb5807dede54aea8be758b81c36824a369c14469f22889dbc79f5`, tests`2b77041a98ca6f4afb8ec0cda6838f827725a249354984e79741086a1cb9bfe2`. Index publication unit68623 exit0/1 PASS/18filtered (`/tmp/cabinet-capture-small-records-index-unit.log`). Native12suites/기존200표본 성능은 session2387/Cargo70525 (`/tmp/cabinet-capture-small-records-native.log`)로 같은 source에서 실행 중이다. task008 shared746/Native207/p95253ms는 변경 전 기준선이며 이 작업의 Native PASS가 아니다. 다른 Cargo 프로세스가 관측되어 해당 소유권이나 host quiet 상태를 추정하지 않으며 종료·source/측정 조건을 함께 판정한다.
- Native2387/Cargo70525 terminal exit0/207 PASS/12 summaries/ignored·filtered0/warnings0 (`/tmp/cabinet-capture-small-records-native.log`). QuickCapture p95 **256ms PASS**, debug/serial/warmup20/sample200 유지; 40표본 구간 p95236/255/264/253/246ms, max242/862/286/836/249ms. 전체 shared roundtrip 포함. Source57d2e33a/tests2b77041a 일치, 기존 Debug target 재사용. 다른 Cargo 관측은 아래 기록대로 보존하며 host quiet나 과거 실패 원인 확정은 주장하지 않는다. 이번 small-record 계약만 완료, `git diff --check` PASS.
- 다음: private draft의 body-preserving 별도 bounds. Index bounds, directory durability·전체 adapter/제품 인수는 후속이며 삭제 비활성 유지.
