# 작업 011: Native Search 복구의 retained whole-store authority
Status: Completed

## 목표와 범위
- [x] current-document startup recovery가 discovery·generation mutation·reconcile·worker·activation/readback 동안 같은 exclusive store와 complete no-active journal proof를 유지한다. Busy/reserved admission은 generation/index를 보존하며 queue effects 전에 거부된다.
- [x] 같은-root borrowed admission을 reconcile/worker에 전달해 nested store/journal acquisition을 피하고 complete per-document scope·Root→Doc/readback을 유지한다. Ack-only generation은 성공이 아니다.
- 제외: asset-only 전체 discovery/rebuild 인증, status Graph enqueue, backup, 삭제 action, app/성능 gate. Current-document-only 복구를 전체 writer 완료로 확대하지 않는다.

## 방법 선택
- 현재 순간: task010 typed borrowed bridge scoped 완료. `recover_opened_projection`는 outer authority 없이 generation usecase를 실행하고 runner는 normal reconcile/run_once를 사용한다. Warm empty recovery는 store busy/reserved 상황에서도 generation 전이를 시도할 수 있다.
- 대상: Native lib recovery composition·runner·claim-taking scoped execution helper, actual synthetic runtime tests.
- 변경 경계: durable deletion journal adapter에 private-field validated no-active snapshot/read-only port를 추가하고 기존 general guard API는 유지한다. Native run/reconcile의 직접 소비자와 recovery runner만 explicit origin/reservation port를 전달한다. Journal의 nested shared gate와 false certificate 위험 때문에 이 직접 경계 확장이 필요하다.
- Readback 경계: generation state usecase가 ack만으로 성공하며 저장 결과를 읽지 않는 것을 actual fake-port RED로 확인했다. 정확한 generation durable readback을 추가하고 직접 bootstrap/repair 소비자 회귀를 포함한다; DTO/상태 형식/port는 변경하지 않는다.
- 위험: recovery 입력 조회 이후 writer 경합, generation false activation, nested shared gate conflict, partial worker/reconcile success를 completion으로 오인.
- 방법: busy/reserved generation no-write actual RED → retained outer store+journal admission → explicit borrowed local origin의 scoped helper → exact readback·retry 회귀. 큰 정리나 신규 제품 API를 추가하지 않는다.
- 종료 기준: busy/reserved no-write와 release/retry, existing corrupt/recovery-required/current-document rebuild regressions terminal PASS; module/API/index·plan/state/context scoped 동기화.

## 검증
- [x] RED: warm empty recovery의 store busy generation mutation actual failure1 재현. Reserved coverage는 typed journal boundary와 함께 추가한다.
- [x] GREEN: runner owns whole-store plus validated no-active journal snapshot; local document proofs retain the snapshot and exact issuer. Ordinary admission is unchanged.
- [x] REVIEW: private-field nonclone journal certificate cannot be forged from a generic lock; writes reject. Exact root/origin, complete scope and generation readback remain required; asset-only completeness 별도.
- [x] DOCS: module/API·affected indexes·major5/plan/state/context scoped 동기화.

## 결과
- RED: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test projection_runtime_tests warm_generation_recovery_does_not_publish_when_store_is_busy --locked --offline` session76310 terminal0 PASS/1 FAIL/ignored0/warnings0/exit101(`/tmp/cabinet-native-generation-busy-red.log`). Busy store 아래 warm empty recovery가 generation을 변경한다. Compile failure가 아니다.
- 추가 발견: deletion journal `list_active`도 자체 namespace의 shared store admission을 취득한다. Outer journal snapshot guard를 보유한 상태에서 ordinary resolver를 전달하면 nested conflict한다. 원래 guard는 일반 `LocalStoreMutationGuard`이므로 namespace equality만으로 no-active validation을 인증하면 안 된다. 검증된 private typed journal snapshot/borrowed read 경계를 먼저 만든 뒤 Native에 조립한다.
- 추가 RED: journal borrowed admission session54988 actual FAIL1/exit101(`/tmp/cabinet-journal-snapshot-borrow-red.log`); document scope nested journal session37357 actual FAIL1/exit101(`/tmp/cabinet-maintenance-document-journal-red.log`); ack-only create/replace session50545 actual FAIL1/exit101(`/tmp/cabinet-generation-readback-red.log`). All warnings0; Native missing trait import session37296 compile failure is not RED evidence and was corrected.
- GREEN: adapter journal/legacy-authority/workspace-claim session44299 terminal38 PASS/failed0/ignored1(parent-executed helper)/warnings0/exit0(`/tmp/cabinet-maintenance-journal-adapter-green.log`). Focused generation/bootstrap/repair/asset-recovery usecases session42941 terminal11 PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-generation-readback-focused-green.log`).
- Native: admission composition session51338 terminal76 PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-native-generation-protected-final.log`); after generation readback change, affected projection/repair final session50153 terminal35 PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-native-generation-readback-final.log`). Both use `--locked --offline`; earlier authoring41 is unaffected by generation-state change, not fresh full-suite certification.
- Scope/index: adapter103/usecase108/Native src6/tests42 concrete paths, missing0/duplicates0; diff check PASS. No auto commit, real-profile I/O, new product API, config/log changes or bulk Native formatting.
- 다음: asset-only completeness·actual repair/status·backup 보호를 이어가며 Phase2 전체 완료 전 삭제 action 비활성.
