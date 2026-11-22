# 작업 037: asset-search recovery 제어 기록의 승인된1MiB 저장·읽기 한도
Status: Completed

## 목표
- [x] Phase1/A1: asset-search recovery의 record/list_pending/complete는 승인된 파일별1MiB(1,048,576bytes)를 공유한다. 초과 입력은 publication 전에typed error로거부하고초과existing 기록은원본보존/명시적오류로처리하며 truncation·false-empty·부분목록을반환하지않는다.
- 인수 기준: actual encoded UTF8/hex·state/attempt/completed의실제값으로producer budget을판정한다. 직전/정확/초과·유효checksum·Unicode, existing초과record/replay/completion no-write, healthy restart/idempotence/namespace 회귀를검증한다.

## 범위
- DurableAssetSearchProjectionRecoveryRepository와기존직접tests·실제recovery/projection Native consumers. Task031의namespace/plain leaf를승계한다. Read metadata 뒤파일이사라지면StorageUnavailable이며genuine initial missing은기존NotFound를유지한다.
- Domain/port/API/형식/문서·원본크기·Home/Inbox64MiB·기존더작은상한변경없음. Projection work1MiB 적용과 unlink durability는독립잔여task다. Root/workspace admission이나recovery activation 조건을완화하지않는다.

## 검증
- [x] RED: existing oversized valid record의list/replay/completion 성공과producer oversized 성공을actual storage로검출한다.
- [x] GREEN/REVIEW: 같은1MiB producer preflight/bounded reader·직전/정확/초과·Unicode·raw bytes 보존·healthy restart/idempotence/namespace.
- [x] 직접repository/recovery·Native projection/Assets/import/backup 관련소비자 및source/기존성능 기준.

## 결과
- RED98753 terminal exit101/0PASS2FAIL/4filtered: valid checksum padded1,048,577byte existing record가list/replay/completion 모두성공했고원래bytes도변경됐다(tuple None,None,None,false). Producer의600,000byte workspace는encoded record가1MiB를넘지만성공publication해recordcount가1→2가됐다(tuple None,2). Actual filesystem 정책미준수를확인했다. 기존record/input은valid Domain/codec이며production은아직수정하지않았다.
- 최소보완예정: actual codec의bounded non-workspace envelope+workspace UTF8 hex checked-size로preflight를계산하고record/complete/path generation 전에적용한다. Private reader는기존plain leaf 후shared bounded1MiB helper를사용한다. 기존상한없는Domain ID에새규칙을추가하거나encoded large string을먼저할당하지않는다. 직전/정확/초과·state/attempt/completed·Unicode의codec parity를unit로확인하고replay/completion no-write와재시작/namespace/직접Native 소비자를검증한다. 필요한codec 추출은동작보존baseline과기능보완을구분한다.
- 승인근거: plan Risks and Decisions의2026-10-08 제어기록 파일별1MiB 정책. 기존source는plain namespace/leaf를검증하지만read_to_string과무제한codec publication을사용한다. Record filename은idempotency key의checksum으로고정길이여서workspace payload budget을실제producer에서검증할수있다. ActualRED 전까지정책구현미완료이며이작업은새규격제안이아니다.
- Tidy First: codec의 workspace 주입 helper만 추출하고 기존 format/checksum을 유지했다. 실행87567은 exit0/기존4PASS/2filtered로 동작 보존을 확인했다. 이후 기능 변경을 별도로 적용했다.
- GREEN70809 exit0/6PASS: 기존 actualRED 2개가 PASS로 전환됐다. Record/complete는 filename/idempotency allocation 전에 bounded codec envelope+checked UTF8 hex 크기를 검사하고 private reader는 plain leaf 후1MiB bounded read를 사용한다. Initial NotFound·invalid completed Conflict·namespace 오류 의미는 유지한다.
- 경계22882 terminal exit0: codec unit4PASS/108filtered(이번 recovery2 + 기존 pointer/identity2), repository9PASS/0filtered. 기존 valid checksum1,048,575/1,048,576byte read/replay/reopen/completion, Unicode actual producer의 두 정확한 길이, 초과 producer no-publication, 같은 idempotency key의 상태/attempt 확대 완료 거부와 bytes 보존을 검증했다. 모든 state/attempt1·10·u32MAX/change kind/completed 값에서 codec 길이 parity와 decode roundtrip을 확인했다.
- 소비자 회귀: direct91681 terminal exit0/usecase22PASS(3summaries)/adapter14PASS(2summaries), 모두ignored/filtered0. 명령: `cargo test -p cabinet-usecases --locked --offline --test asset_search_projection_recovery_tests --test import_asset_operation_tests --test asset_detail_unlink_tests -- --test-threads=1`; adapter는 recovery/work repository 두 target을 같은 옵션으로 실행했다. Native99145 관련7 suites 실행 중, 로그 `/tmp/cabinet-asset-recovery-byte-envelope-native.log`. 종료 증거 전에는 task를 완료하지 않는다. Source 시작 grouped SHA256: Core52cbf01c69fb6796db7c863a06c4509f3e4f0aee66ad6f9e0c789e0cf3f0ed9b / Adaptersdfdc886e7d9bc441ae681c0a26feadb6ad193fd5d02604adc9715d08f6b59169 / Native2b0a5b40499566124e6f066c161d33212698dd6c5dab2ea3b72c1047e283a4ae. Manifest 변경 없음.
- Review: 이번 production 변경은 recovery repository에 한정했다. Domain/port/DTO/Native/UI/config/log와 storage schema/checksum은 변경하지 않았다. Size preflight는 actual bounded envelope와 checked workspace UTF8 hex 길이이며 read의 초과/UTF8/namespace 오류를 기존 typed error로 전달한다. Observed missing은 StorageUnavailable로 처리한다. `git diff --check`와 변경 파일의 TODO/FIXME/dbg/print 검색에서 새 문제 없음. 기존 dirty namespace 변경을 보존했다. 기존 target/debug 재사용, 새 빌드 경로·Docker·사용자 데이터 삭제 없음.
- Native99145 terminal exit0/129PASS/7summaries/ignored·filtered0: import28/backup5/recovery6/Assets17/attachment17/projection38/QuickCapture18. 명령은 `cargo test -p cabinet-desktop-shell --locked --offline`에 위7 runtime test target과 `-- --test-threads=1`을 지정했다. `/tmp/cabinet-asset-recovery-byte-envelope-native.log`가 종료 근거다. QuickCapture의 기존 debug/serial warmup20/sample200/p95≤300ms assertion이 PASS다. 성공한 test harness가 실제 p95 숫자를 캡처했으므로 임의 수치를 적지 않는다. 시작/종료 Core/Adapters/Native grouped hash와 Cargo.toml/fa146d4d·Cargo.lock/73e5f339·Native manifest/9710b8d0가 일치한다.
- 완료 범위: recovery1MiB 계약만 scoped 완료. 같은 target/debug를 재사용했고 synthetic fixture는 테스트의 own-root Drop으로 정리됐다. Native 회귀 중 다른 Cargo 프로세스가 관찰됐으나 건드리지 않았으며 host 안정성·인과/전체제품 인증을 주장하지 않는다. 기존 FAIL 증거를 보존한다.
- 다음: 문서 projection work 큐1MiB는 독립 task038로 검증한다. Asset-search work는 기존64KiB reader 계약을 유지하며 producer parity는 독립 미확인으로 남긴다. Unlink durability·최신 전체A1 gate와 Phase2~4는 미완료다.
