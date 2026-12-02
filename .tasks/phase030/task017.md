# 작업 017: Inbox index invalidation의 durable absence
Status: Completed

## 목표
- [x] Phase1B/A1: 기존 index 삭제와 이미 없는 index 재시도 모두 owned directory barrier 및 plain exact absence 확인 후에만 metadata mutation을 시작한다.
- 인수 기준: index parent barrier 실패 시 metadata new/CAS는 write하지 않고 StorageUnavailable을 반환한다. Index 제거 자체는 rollback하지 않는다. 재시도에서 기존 facts/status/revision과 다른 문서 metadata를 보존한다. 제거 이후 index가 재생성되거나 redirect되면 성공 금지. Stale CAS는 barrier나 write 없이 기존 결과 유지.

## 범위
- `local_capture_note_store.rs`의 `invalidate_inbox_index`, private deletion completion/fault seam; 직접 Store/lib와 Native 소비자 및 source index.
- 직접 영향: 기존 ancestor/parent 권한 실패4개는 이제 publication 이전 invalidation에서 차단되므로 no-metadata-write/Applied retry를 검증한다. Late publication partial failure/revision 보존·stale CAS no-write는 private writer의 barrier 실패 테스트로 계속 검증하며 기존 gate를 면제하지 않는다.
- 제외: metadata deletion/discovery, fixed index capacity, domain/port/schema/config/log, atomic helper, 다른 projection. Root→Doc/full file sync/metadata-before-index readback와 checkpoints 유지.

## 검증
- [x] RED: same-Mac synthetic index directory0o300에서 existing 및 absent invalidation/new/CAS가 metadata를 변경하지 않아야 함.
- [x] GREEN/REVIEW: after-barrier recreated leaf/redirect fail closed, no rollback/foreign bytes 보존, replay/stale CAS/10k query 회귀.
- [x] Lib/Store와 Native12 debug/serial/warmup20/sample200/p95≤300ms terminal/source 확인.

## 결과
- 최종 Native5305/Cargo55207 terminal exit0/12summaries/208 PASS/0failed·ignored·filtered/warnings0 (`/tmp/cabinet-capture-index-invalidation-native.log`), samedebug/serial20warmup200samples/p95277ms≤300. Window p95331ms/max951ms도 전체 표본에 유지되며 모든 요청/host 안정성 인증은 아니다. Sourcef8b6d659/tests634d3af4 atNative launch→terminal unchanged, atomic17a404ae/runtime600736eb/perf4d6510ea unchanged. Lib71/Store60와 actual RED2+1/review를 함께 확인해 scoped 완료; Phase1 전체와 삭제 action 미완료. 다음 task018은 metadata removal/absent retry의 durable acknowledgment와 index repair만 검증한다.
- Lib10774 terminal exit0/71 PASS/0ignored·filtered/warnings0 (`/tmp/cabinet-capture-index-invalidation-lib-final.log`) atf8b6d659/tests634d3af4. Store60 PASS atsame production behavior; latest edit test-only unwrap correction. Review confirms invalidation first initializes validated owned index parent then remove→owned directory sync→plain exact absence; absent retry retains barrier; no rollback/foreign write; stale CAS returns before invalidation. New late index publication failure unit confirms Processed/revision2 retained and stale retry no-write after earlier invalidation succeeded. Metadata deletion remains separate unmodified path. Native12/debug/serial20warmup200samples/300ms gate executing (`/tmp/cabinet-capture-index-invalidation-native.log`); task017 remains In Progress. git diff --check PASS.
- Store8554 terminal exit0/60 PASS/0ignored·filtered/warnings0 (`/tmp/cabinet-capture-index-invalidation-store-final.log`) at843f1228/tests634d3af4. Review pending lib initially22893 exit101 (new test-only unwrap Debug bounds3); only new test assertions corrected to existing unwrap_or_else pattern, current sourcef8b6d659299c333959f15a14ad92a456bcdef11c0b4fd22fbf0135767d797ce8/tests634d3af445901beea562ecb875f0d408dfe41c9d1f55fcdcf84b74ccc74a7e6f. Lib10774 executing; Native latest NOT RUN. First GREEN67511 exit101/2 FAIL from missing fresh index parent; minimal validated owned parent initialization added. First fullStore40677 exit101/56 PASS4FAIL captured old post-publication assumptions, not suppressed; direct public tests now assert earlier no-write and narrow late-barrier unit preserves original post-publication contract. Fresh/absent retries, recreated/redirect index no rollback/foreign preservation, stale guard no barrier intended; full gate remains unproven.
- Actual RED26880 terminal exit101/0 PASS/2 FAIL/58filtered (`/tmp/cabinet-capture-index-invalidation-red.log`): existing index invalidation 뒤 new metadata와 CAS Processed/revision2가 저장돼 보존 기준 실패. Absent RED84277 terminal exit101/0 PASS/1 FAIL/59filtered (`/tmp/cabinet-capture-index-invalidation-absent-red.log`): 이미 없는 index도 new metadata 저장. Sourceaa44b7e0/testsat absent2e1e3f88. Minimal invalidation now applies existing owned directory sync and plain exact absence before callers proceed. Index/metadata publication sync/readback remains unchanged. 직접 GREEN 실행 중; 전체 gate 미검증.
- 기준선: task016 Captureaa44b7e0/testsf5a2653f, lib68/Store58/Native208 PASS, p95281ms. `remove_plain_file`는 remove 이후 directory barrier/exact absence가 없다는 source suspicion이다. 실제 RED 전 결함 확정하지 않는다.
- 다음: invalidation 경계 실제 RED→최소 보완→직접 회귀. Phase1 전체와 삭제 action 비활성 유지.
