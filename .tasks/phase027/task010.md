# 작업 010: whole-store proof의 workspace admission 차용 경계
Status: Completed

## 목표와 범위
- [x] 같은 app-root의 실제 whole-store lease를 명시적으로 차용해 nested shared-store acquisition 없이 workspace lease를 발급한다. foreign proof는 I/O 전에 거부하고 lifetime으로 outer proof를 유지한다.
- [x] Local document mutation authority가 normal/borrowed local claim의 exact provenance와 같은 namespace를 검증한다. Fake port/foreign origin/foreign Doc guard가 local authority를 우회하지 못한다.
- 제외: actual generation/rebuild/repair orchestration, asset-only catalog/rebuild, status/backup/삭제 action, app/성능 인증. 이 bridge는 no-reservation journal proof나 완전한 rebuild 인증의 대체가 아니다.

## 방법 선택
- 현재 순간: task009 input namespace/quota scoped 완료. Native whole recovery에 outer exclusive store를 그대로 감싸면 기존 worker/reconcile의 shared store 재획득이 conflict한다. Core guard는 exact issuing-port pointer, local authority는 concrete normal-origin namespace를 검증한다.
- 대상 언어·실행 단위: Rust adapter의 lifetime-bound borrowed claim과 local document authority, synthetic OS lock/current record integration tests.
- 지배적 위험: forged/foreign proof, nested claim 충돌, origin pointer 오인, outer guard보다 오래 사는 workspace lease와 보호 누락.
- 선택한 방법론·패턴: 최소 typed bridge와 runtime RED → same-origin 검증/borrowed lifetime → workspace-only OS lock; sealed local origin 경계로 기존 provenance를 유지한다. Domain/usecase에 filesystem 타입을 누출하지 않는다.
- 검증 근거·종료 기준: borrowed local scoped admission, ordinary writer exclusion, wrong store/root/origin/Doc proof no-write, release/retry 및 기존 claim/legacy authority 집중 tests; Native 영향 회귀·API/module/index와 기준 문서 동기화.

## 검증
- [x] RED: explicit borrowed admission이 normal shared gate를 재획득해 Conflict하는 actual runtime failure1 확인. 새로운 origin 계약은 GREEN integration/compile-fail로 검증했다.
- [x] GREEN: borrowed lifetime·same namespace·exact issuer, workspace-only OS lease, normal writer exclusion 및 release/retry.
- [x] REFACTOR: 대상 adapter/test 4개만 format; 대규모 이동·unrelated formatting 없음.
- [x] DOCS: source/module/API/index·plan/state/context/major5 scoped 상태.
- [x] REVIEW: private fields와 non-cloneable store proof; sealed local origins+exact pointer+same-root Doc 검증. Journal/complete rebuild certificate 대체 아님.

## 결과
- 변경: `borrow_store_authority`의 exact namespace preflight, lifetime-bound workspace-only lease; sealed `LocalWorkspaceMutationOrigin`으로 normal/borrowed port만 local authority가 허용하며 exact issuing-port guard 검증을 유지한다.
- RED: focused `explicit_borrowed_store_claim_does_not_reacquire_shared_store_admission` actual0 PASS/1 FAIL/exit101(`/tmp/cabinet-borrowed-store-admission-red.log`); compile 오류 아님.
- GREEN: `cargo test -p cabinet-adapters --test local_workspace_mutation_claim_tests --test local_legacy_document_mutation_authority_tests --locked --offline` session85239 terminal23 PASS/failed0/ignored1(parent process helper)/warnings0/exit0(`/tmp/cabinet-borrowed-store-admission-green.log`).
- Type contracts: `cargo test -p cabinet-adapters --doc local_workspace_mutation_claim --locked --offline` session95850 terminal2 compile-fail PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-borrowed-store-compile-contract.log`): external fake seal implementation and outer store drop before live lease cannot compile.
- 영향: Native projection_runtime/projection_repair_operation/document_authoring tests `--locked --offline` session81572 terminal73 PASS/failed0/ignored0/warnings0/exit0(`/tmp/cabinet-borrowed-store-native-impact.log`). Actual maintenance/asset-only/app/성능 인증 아님.
- 문서: module/API·adapter index103 concrete paths/missing0/duplicates0·major5/plan/state/context 동기화; diff check. 이전 test 결과를 전체 writer 완료로 확대하지 않는다.
- 위험/다음: 실제 maintenance는 outer store+complete no-active journal proof를 discovery부터 generation publication/readback까지 유지하고 이 adapter를 조립해야 한다. Asset-only source와 rebuilt asset index 검증도 별도 충족하며 Phase2 전체 완료 전 삭제 action을 켜지 않는다.
