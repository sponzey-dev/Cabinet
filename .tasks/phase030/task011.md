# 작업 011: Import operation publication의 directory barrier와 exact readback
Status: Completed

## 목표
- [x] Phase1B/A1: Import operation create/replace/동일 create 재시도의 성공은 record file sync+rename, 소유 app-root까지만 directory chain sync, bounded exact identity/state readback 뒤에만 반환한다.
- 인수 기준: same-Mac synthetic에서 directory barrier 또는 publication readback 실패를 성공으로 보고하지 않는다. 이미 rename된 record는 삭제/rollback하지 않고 typed error와 exact retry로 마감한다. 재시도는 중복 record/상태 후퇴 없이 남은 barrier를 완료한다. Expected-state conflict는 no-write, redirected namespace/16KiB record budget 유지.

## 범위
- `durable_asset_import_operation_repository.rs`의 create/replace publication 및 replay 완료 판정; 직접 tests/source index. 기존 projection/ownership의 root-bounded directory sync 계약을 참고한다.
- 공통 atomic helper/global 설정/port/schema/OS lock/epoch/asset 원본·cleanup 정책은 변경하지 않는다. Import repo의 정확한 existing-record create 의미(AlreadyExists)를 유지하되 그 기록의 barrier/readback을 인증한다.
- Index bounds와 Document/Capture directory durability는 별도 남은 작업이다. 이 항목은 index를 완료하거나 범위를 축소하는 대체가 아니다. 같은 Phase1B에서 독립적인 publication 안전성 계약부터 닫는다. 삭제 활성화 금지.

## 검증
- [x] RED: 격리 directory의 write/execute 허용·read 차단으로 rename 성공 뒤 directory open/sync를 수행할 수 없는 환경에서 create가 성공하는지 실제 확인한다. 원래 fixture permissions는 RAII로 복구한다(사용자/app/system 경로 권한 변경 없음).
- [x] GREEN: file publication 이후 owned directory chain barrier 및 bounded exact operation readback; existing create replay에도 동일 마감.
- [x] REVIEW: after-rename failure를 rollback/성공으로 오인하지 않음, barrier가 root 위로 올라가지 않음, 같은 caller authority와 schema/bounds 유지. Controlled per-instance/private test seam 필요 시 publication 뒤 readback drift/no-success를 검증하되 production global hook 금지.
- [x] 회귀: 직접 import repository/runtime/recovery suites와 Native12suites·기존 Capture300ms gate. 실제 OS restart readback은 측정하되 power-loss 인증으로 주장하지 않는다.

## 결과
- 변경: repo의 publication 후 소유 root까지 directory chain sync와16KiB bounded exact operation readback을 추가했다. Existing create도 persisted record를 그대로 barrier/readback한 뒤 AlreadyExists를 반환한다. Conflict는 기존 no-write를 유지하고 after-rename error는 rollback하지 않는다. 공통 atomic helper/port/schema/config/log/authority/epoch 변경 없음.
- RED71548 terminal exit101/1 FAIL/16filtered (`/tmp/cabinet-import-publication-barrier-red.log`): 실제 directory open PermissionDenied에서도 create가Created를 반환했다. 추가 publication-readback fixture 및 replay24381 exit101/1 PASS/2 FAIL/ignored0/15filtered (`/tmp/cabinet-import-publication-barrier-replay-red.log`): Created/AlreadyExists 모두 barrier 없이 성공. Filter는 기존 near-budget publication1도 실행했으므로 합산1 PASS를 기록한다. 원래 directory permissions는 RAII/drop으로 복구했다; 사용자/app/system 경로 권한 변경 없음. Record가 rename돼 실제 get으로 읽힘을 확인한 뒤 fail을 판정했다.
- Tidy seam: 정상 no-op인 private argument-owned after-publish 경계를 분리하고 baseline39097 exit0/16 PASS/2filtered (`/tmp/cabinet-import-publication-seam-baseline.log`)로 기존 동작을 확인했다. Global/runtime hook·public API 없음. Unit readback RED69820 exit101/0 PASS/3 FAIL/19filtered (`/tmp/cabinet-import-publication-readback-red.log`): corrupt bytes/valid state drift/missing leaf를 모두 Ok로 반환했다.
- GREEN6632 exit0/unit3 PASS/19filtered (`/tmp/cabinet-import-publication-green-mixed.log`). 같은 필터의 integration0 tests/18filtered는 미검증으로 제외했다. 별도 Store24451 exit0/20 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-import-publication-store-green.log`): failed create/replay/replace, reopen published state, stale conflict/no-write 및 exact-current retry/no-duplicate, root 밖 unreadable parent를 방문하지 않음과 기존 namespace/bounds/schema/cleanup intent 포함. `git diff --check` PASS.
- Source SHA256`6b6091ea6e1f4992318776790b98de6a5ce1a41e99cd4084cdef4181746c5011`, tests`56c97ee19a674d4d5176675252b7c19b8471349f3696a4f1fe1df79055df726f`. 직접 runtime/recovery consumer는 Native import suite임을 import 검색으로 확인했다. task010 Native207/p95267ms는 변경 전 기준선이며 이 작업의 Native 인증이 아니다.
- Native12suites/기존 Capture p95 gate는 session91970/Cargo45884 (`/tmp/cabinet-import-publication-native.log`)로 같은 frozen source에서 실행 중이다. 별도 Cargo45398도 관측됐으나 소유권/host quiet를 추정하거나 중지하지 않는다. 기존 Debug target 재사용, 새 package/Docker 자원 없음. 실제 reopen readback은 power-loss 인증이 아니다.
- Native91970/Cargo45884 terminal exit0/207 PASS/12 summaries/ignored·filtered0/warnings0 (`/tmp/cabinet-import-publication-native.log`). QuickCapture p95 **260ms PASS**, debug/serial/warmup20/sample200 그대로; 구간 p95=250/260/290/237/272ms, max258/293/991/245/794ms. Shared roundtrip 포함 전체 종료 및 source6b6091ea/tests56c97ee1 일치. Direct Store20/unit3와 이번 publication 계약만 완료한다. 과거 실패 원인 또는 power-loss/전체 제품 인증을 주장하지 않는다. `git diff --check` PASS.
- 다음: Document journal directory barrier/readback. Index bounds·Capture directory durability·discovery progress와 전체 gate는 미완료이며 삭제 비활성 유지.
