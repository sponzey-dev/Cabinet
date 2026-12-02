# 작업 021: Home 문서 변경의 완전한 저장 snapshot 보존
Status: Completed

## 목표
- [x] Phase1B/A1: Home UpsertRecent/RemoveDocument가 UI query limit 때문에 유효한 기존 favorite/tag/unfinished/다른 문서 항목을 영구 누락시키지 않는다.
- 인수 기준: 저장된 각 목록101개는 유효한 기존 port 입력이다. 조회는 요청 limit을 유지하되, Upsert는 명시적 recent/change capacity 외 목록·summary/status를 보존하고 Remove는 정확한 대상 문서만 제거한다. 재시작 전체 codec readback으로 판정한다. 실패 시 기존 typed error/no unauthorized write 유지.

## 범위
- `local_workspace_home_projection.rs`의 query와 mutation authoritative reload 구분, 동일 파일 private unit 및 기존 Home direct/Native 소비자.
- 근거: port의 query limit≤100은 조회 범위일 뿐 `WorkspaceHomeProjection::new`에는 저장 목록100 제한이 없다. 현재 mutation은 limited query를 다시 저장하므로 저장 목록 overflow 항목 손실이 의심된다. Actual RED 전 결함 확정하지 않는다.
- 제외: 새 저장 용량·byte/entry budget, schema/port/API, 다른 projection/worker, UI/config/log/atomic helper 변경. task020 full sync/barrier/readback/queue join/Root→Doc 유지. Global Home query memory/I/O budgets는 별도 미완료로 유지한다.

## 검증
- [x] RED: 101 entries/category fixture에서 Upsert와 Remove의 전체 저장 codec readback 손실.
- [x] GREEN/REVIEW: authoritative reload 후 변경과 limited query 분리; status/summary/정확한 삭제/재시도 및 namespace 오류 유지.
- [x] 직접 Home lib/projection/mutation + 같은 Native12 debug/serial20warmup200samples/300ms terminal/source gate.

## 결과
- 최종 Native81477 terminal exit0: 209PASS/12summaries/0failed·ignored·filtered/warnings0; QuickCapture debug/serial20warmup200samples p95294ms≤300. Window p95는284/302/280/276/282ms이며 모든200개 표본으로 전체 기준을 판정했다. Home5a8805f9e142dc28c5626af7f5fe055800ec04990394f0823609c88a1d3743c5/Queue95f708f364b5827d23ee8abad02e03a8c550cb8bdd94e39f12d0907a280176c6/NativeQuickCapture86c07532143d9391cf15233e9989f12c1d611e21c5f3c232dfa961565289417e 현재 일치. `/tmp/cabinet-home-authoritative-native.log`. RED2→lib88/direct18/Native209 PASS로 이 계약만 완료. 전체 Phase1/query budget/원본 삭제/제품 인증은 미완료; 과거 성능 FAIL과 window302ms 보존.
- Direct49716 terminal exit0/18PASS/2summaries(mutation4/projection14)/0ignored·filtered/warnings0 (`/tmp/cabinet-home-authoritative-direct.log`) atHome5a8805f9/Queue95f708f3 unchanged. Lib88/direct18 PASS and RED2 review preserve limited read results, raw storage101 records, per-category mutation policy, namespace errors and durable publication. Same Native12/debug/serial20warmup200samples/300ms executing (`/tmp/cabinet-home-authoritative-native.log`); current Native not yet proven, task021 In Progress. Task020209/284ms is previous source only. Source frozen/no further code edits while gate runs. git diff --check PASS.
- Actual RED12894 terminal exit101/0PASS2FAIL/86filtered/warnings0 (`/tmp/cabinet-home-authoritative-red.log`): task020 production baselineHome0af5742a에 추가한101/category tests에서 Upsert favorites101→100, Remove target0 후 recent100→99 손실이 재현됐다. RED 전체 파일 SHA는 별도 캡처하지 않았으므로 기존0af5742a를 추가 테스트 포함 identity로 주장하지 않는다. Minimal private `load_projection`을 query와 mutation이 공유하되 query에서만 apply_limits; mutation은 모든 유효한 저장 항목에 기존 mutation policy 적용. Lib56560 exit0/88PASS/0ignored·filtered/warnings0 atHome5a8805f9e142dc28c5626af7f5fe055800ec04990394f0823609c88a1d3743c5 (`/tmp/cabinet-home-authoritative-review.log`). Query limit1·Upsert capacity1 유지, favorites/tags/unfinished101·summary 보존과 정확한Remove PASS. Existing namespace/publication/metadata-device/queue worker tests 유지. Direct Home consumers running; current Native NOT RUN, task incomplete. No new capacity/schema/port/UI/config/log/atomic/queue/lease changes, global query budget unresolved/separate; git diff --check PASS.
- 기준선: task020 Home0af5742a/Queue95f708f3/NativeQuickCapture86c07532, lib86/direct28/Native209 PASS/p95284ms. WholePhase1 인증이 아니다.
- 다음: task022에서 saturated recovery discovery가 stale prefix 뒤 current 작업을 발견하는지 실제 소비자로 검증한다. 과거 pending 문구는 실행 당시 이력이며 최종 상태는 위 종료 증거를 따른다.
