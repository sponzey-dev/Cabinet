# 작업 010: Private Capture draft의 body-preserving bounded I/O
Status: Completed

## 목표
- [x] Phase 1B/A1: 기존65,536 raw UTF8 body bytes 계약을 유지하면서 draft JSON을 metadata+실제 max1 read로 제한하고 load할 수 없는 draft를 publish하지 않는다.
- 인수 기준: 같은 Mac synthetic에서 최대 본문(한글/Unicode/control JSON escaping 포함) save→reopen 정확한 facts/body 보존. Oversized valid JSON/invalid UTF8 load는 기존 CorruptedRecord/no-rewrite;65,537 body bytes save와 과대 facts/escaped envelope save는 기존 draft를 보존한 채 거부. discard/namespace·현재 Capture lifecycle 유지.

## 범위
- LocalCaptureNoteStore의 DraftFile read/write와 직접 store tests/source index만 변경한다. 최대 body65,536 bytes 및 control record16KiB envelope에 맞춰 JSON worst-case6배 escaping을 허용하는 별도 private budget을 도출한다(작은 record16KiB 전체 cap을 draft에 적용하지 않는다).
- DTO clone 전에 raw body/facts를 검사하고 body 없는 envelope 및 최종 encoded budget을 검사한다. 기존 큰 bytes는 truncate/삭제/migration하지 않는다. index·count/pagination·directory durability·port/schema/config/log/authority·삭제 활성화는 제외한다.

## 검증
- [x] RED: 기존 save의65,537 body publication과 초과 valid JSON load 성공을 실제 검출한다.
- [x] GREEN: raw body policy+bounded read+encoded envelope 검사, 기존 draft no-write.
- [x] REVIEW: body source data loss/trim 없음, worst-case escaping의 정상 최대 본문 유지, 기존 typed 오류와 plain namespace 유지.
- [x] 회귀: Store 전체와 Native12suites/QuickCapture warmup20/sample200/p95≤300ms.

## 결과
- 변경: draft에400KiB (=65,536*6+16KiB) bounded read를 적용했다. Save는 DTO body clone 전65,536 byte canonical body/facts를 검증하고 empty-body envelope16KiB 및 full encoded400KiB를 검사한다. Load는 bounded JSON에서 body source를 move해 envelope를 검사하고 기존 Domain DocumentBody policy/CRLF 정규화를 그대로 사용한다. Atomic file sync/namespace/port/schema/config/log 변경 없음; Index bounds와 directory durability는 후속이다.
- RED12177 exit101/0 PASS/2 FAIL/28filtered (`/tmp/cabinet-capture-draft-budget-red.log`):65,537 body save와400KiB+1 valid JSON load 성공. GREEN76208 exit0/2 PASS/28filtered (`/tmp/cabinet-capture-draft-budget-green.log`). 추가 경계 후 Store29313 exit0/33 PASS.
- Review RED67403 exit101/1 FAIL/33filtered (`/tmp/cabinet-capture-draft-line-ending-red.log`): 초기 load raw-length guard가 기존 domain CRLF normalization 뒤60,000 bytes인 legacy source를 잘못 거부했다. 해당 guard만 제거해 Domain이 기존 body 판단을 수행하도록 했다. Save의canonical body budget/read400KiB/envelope16KiB는 그대로 유지한다.
- Reviewed Store6660 exit0/34 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-capture-draft-budget-reviewed-store.log`): max ASCII/한글/control source roundtrip, exact400KiB publication/reopen,1byte envelope/read growth, huge raw/escaped facts·invalidUTF8 no-rewrite, CRLF 호환성과 기존10k Inbox/CAS/namespace 포함. `git diff --check` PASS.
- Source SHA256`efa03e101ec5ac42ae6d14dfd59f7a1c7ee87a206b5a8d9d36f46a92a15d6fd1`, tests`a8bcf0725112b8e4b9b4450d36a2d0e9c7b60f61d7e322eeb9443831c7bdb0a7`. Index unit44848 exit0/1 PASS/18filtered (`/tmp/cabinet-capture-draft-budget-index-unit.log`). Native12suites session91867/Cargo2322 (`/tmp/cabinet-capture-draft-budget-native.log`)를 같은 frozen source로 시작했다. task009 Native207/p95256ms는 변경 전 기준선이며 최신 Native PASS가 아니다. 기존 Debug target 재사용, 새 package/Docker 자원 없음.
- Native91867/Cargo2322 terminal exit0/207 PASS/12 summaries/ignored·filtered0/warnings0 (`/tmp/cabinet-capture-draft-budget-native.log`), QuickCapture p95 **267ms PASS**, debug/serial/warmup20/sample200 그대로. 구간 p95=268/260/251/255/265ms, max284/892/289/807/295ms. 전체 shared roundtrip 포함, sourceefa03e10/testsa8bcf072 일치. Store34/unit1와 scoped 계약 완료; 과거 실패 원인 전체나 제품 인증을 주장하지 않는다. `git diff --check` PASS.
- 다음: 남은 directory durability와 index bounds를 별도 task로 진행. 전체 adapter/제품 인수는 미완료이며 삭제 비활성 유지.
