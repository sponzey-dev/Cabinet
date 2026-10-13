# 작업 018: Inbox metadata 삭제 재시도의 durable acknowledgment
Status: Completed

## 목표
- [x] Phase1B/A1: 문서 삭제 후 Capture metadata cleanup은 metadata unlink/absent retry의 owned directory barrier와 exact absence, target 없는 index의 durable publication 후에만 Deleted/Missing을 반환한다.
- 인수 기준: metadata가 이미 없어도 barrier 실패는 StorageUnavailable, stale index는 재구축하고 다른 metadata를 보존한다. Corrupt/redirect/불완전 discovery는 성공 또는 참조0으로 변환하지 않는다. 실패한 삭제는 rollback하지 않고 동일 cleanup 재시도로 마감한다.

## 범위
- `local_capture_note_store.rs`의 deletion port, private metadata remove completion 및 index repair error mapper. 직접 Store/lib와 기존 Native document deletion/Inbox 소비자.
- Root→Doc/immutable facts/revision/full file sync/metadata publication/index invalidation/300ms/checkpoints 유지. Metadata path만 제거; canonical document/history/assets를 함께 삭제하지 않는다.
- 제외: metadata discovery 새 정책/index capacity, Domain/UseCase/port/API/schema/config/log/atomic helper, 다른 projection.

## 검증
- [x] RED: synthetic absent metadata parent0o300에서 false Missing; metadata 삭제 뒤 stale index가 남은 interruption 재시도에서 current Inbox 일치.
- [x] GREEN/REVIEW: first-run absence, live unlink barrier failure→restart retry, after-barrier recreated/redirect no rollback/foreign 보존, corrupt neighbor index repair fail closed.
- [x] Lib/Store와 Native12 debug/serial/warmup20/sample200/p95≤300ms terminal/source 일치.

## 결과
- 최종 Native36970/Cargo76707 terminal exit0/208 PASS/12summaries/0failed·ignored·filtered/warnings0 (`/tmp/cabinet-capture-metadata-removal-native.log`) atCapturea4e05736/testscd2428e3, atomic17a404ae/runtime600736eb/perf4d6510ea unchanged. Same debug/serial20warmup200samples p95283ms≤300. Window p95321ms/max970ms 포함 전체 표본 유지; 모든 요청/host 안정성 인증 아님. Lib73/Store65와 RED2/review를 함께 확인해 scoped 완료. Phase1 전체/삭제 runtime/Assets/앱 인증은 미완료. 다음 task019 Home projection namespace redirect no-foreign-I/O 검증.
- GREEN56387 terminal exit0/2 PASS/60filtered/warnings0 (`/tmp/cabinet-capture-metadata-removal-green.log`). Latest lib28360 exit0/73 PASS/0ignored·filtered/warnings0 (`/tmp/cabinet-capture-metadata-removal-lib-review.log`), fullStore99415 exit0/65 PASS/0ignored·filtered/warnings0 (`/tmp/cabinet-capture-metadata-removal-store-review.log`) atCapturea4e05736b240f38ad1ca315cfff488ea977956daa47c385371ffe5732afcb924/testscd2428e305b765f04a39f4f35a0211340724014acf27ca474a63ce8a0cbd954a. Review: validated owned parent initialization, remove→same owned chain sync→plain exact absence on both live/missing path, mandatory index invalidation/rebuild durable publication, no rollback or corrupt-neighbor suppression; first-run/restart/redirect/foreign bytes and 10k query covered. No canonical/history/asset/domain/port/schema/config/log changes. Existing index rebuild error mapper remains unchanged; no new typed storage classification claim for that separate boundary. Atomic17a404ae/runtime600736eb/perf4d6510ea unchanged. Native12/debug/serial20warmup200samples/300ms executing (`/tmp/cabinet-capture-metadata-removal-native.log`); task018 In Progress/latest whole gate unproven. git diff --check PASS.
- Actual RED85250 terminal exit101/0 PASS/2 FAIL/60filtered/warnings0 (`/tmp/cabinet-capture-metadata-removal-red.log`) atf8b6d659/testsd4357903: absent metadata directory denied returned Missing and stale target index survived successful Missing, making current Inbox query fail. Minimal deletion now reads/validates metadata first, invalidates index, validates/initializes only owned metadata parent, remove→owned directory barrier→plain exact absence and rebuilds index before Deleted/Missing. No rollback/history/asset mutation or port change. GREEN56387 executing (`/tmp/cabinet-capture-metadata-removal-green.log`); late failure/retry/redirect/fresh/corrupt-neighbor review and Native pending.
- 기준선: task017 scoped complete atCapturef8b6d659/tests634d3af4, lib71/Store60/Native208/p95277ms. Deletion Ok(None) early Missing과 plain unlink 뒤 metadata directory barrier 부재는 source suspicion이다. Native current document deletion이 이 port error를 RecoveryRequired로 변환해 pointer 삭제를 보류함을 확인; port signature/유스케이스는 유지한다.
- 다음: 실제 RED→좁은 removal/repair→직접 소비자. 전체 Phase1/삭제 action 미완료.
