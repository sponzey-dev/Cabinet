# 작업 023: 복원 startup recovery의 stale-prefix 진행
Status: Completed

## 목표
- [x] Phase1B/A1: committed restore의 stale prefix가 limit1을 채워도 뒤의 authoritative current restore가 fresh startup에서 복구/handoff된다.
- 인수 기준: 정렬된 stale→current restore fixture, limit1의 fresh runtime 호출에서 current version handoff1/recovered1; current/history/journal 불변. Handoff 실패는 RecoveryRequired, fresh retry는 no-append로 완료. Root→Doc와 exact current/catalog/asset authority 유지.

## 범위
- journal private restore after-operation page와 local_restore_projection_recovery_runtime.rs committed 소비 및 직접 tests/source index만 수정한다.
- public prefix list/limit1..1000/schema 유지; leased authoritative stale만 actionable budget에서 제외한다. Busy/unknown/current는 budget 소비. Claimed/RecoveryRequired의 기존 경계는 변경하지 않는다.
- 제외: canonical restore mutation, 삭제 활성화, 전체 directory allocation/Busy fairness/index budgets, config/API/MCP/UI.

## 검증
- [x] RED: stale sorted prefix 뒤 current restore가 limit1 fresh runtime에서도 누락되는 실제 fixture.
- [x] GREEN/REVIEW: 여러 stale pages, handoff 실패/재시도, invalid limit/public prefix, Busy/missing/삭제 authority 및 exact journal/history 보존.
- [x] 직접 journal/restore/attachment consumers 및 변경 source의 Native restore/attachment/projection 소비자 terminal gate.

## 결과
- Native53714 terminal exit0/132PASS/7summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-restore-discovery-native.log`. Authoring41/mutation17/attachment17/projection38/repair12/backup recovery6/roundtrip1. 시작/종료 adapter aedce8df7b610760a5cc2c6337de4a4f5db0826128a20bf5e5e5e8669e8fd357/Native f1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1 일치, Cargo manifest/lock 유지. Direct REVIEW63PASS와 함께 이 committed discovery 계약만 완료한다. Source/docs 정합성, git diff --check PASS, 신규 artifact/container/자동commit 없음. Whole Phase1 및 삭제/최신 제품 인증은 미완료다.
- 선행: task022 full75507 exit0/1527PASS와 Native53337 exit0/209PASS/p95278ms 종료 후 착수. 기존 target/debug 재사용, 동일 실행 중 covered source 변경 없음.
- RED47044 terminal exit101/0PASS1FAIL/11filtered/0ignored: `/tmp/cabinet-restore-discovery-red.log`. 두 committed restore 중 sorted restore-a가 stale이고 restore-z가 current인데 fresh limit1 recovered0(expected1). Canonical fixture 생성은 성공했고 지정된 인수 assertion에서 실패했다.
- 최소 구현: private restore after-operation pages, exact parser/plain/bounds 검사 후 cursor filter, committed stale만 budget credit 반환. Claimed/RecoveryRequired/public prefix 및 Root→Doc/live reload/current catalog/assets/handoff는 유지한다. 기존 recover 전체 deferred는 세 상태 batch 합계이므로 새 global limit로 축소하지 않는다.
- GREEN32877 terminal exit0/63PASS/3summaries/0failed·ignored·measured·filtered: `/tmp/cabinet-restore-discovery-green.log` journal29/attachment22/restore12. 이후 새 loop 들여쓰기 정리와 fixture stale3pages·Root-held handoff 실패→fresh retry/no-append/public prefix 보존 보강만 수행했다. REVIEW61080은 동일3suites 실행 중이며 terminal 전 PASS 아님.
- REVIEW61080 terminal exit0/63PASS/3summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-restore-discovery-review.log`. Journal invalid limit/corrupt/exact namespace, 기존 Busy/missing/deleted-current fixture와 새 stale3pages/failed-handoff/fresh retry PASS. Final runtime SHA57b09b96b39f12887845189fd3e56b420a77012edf8fb071c112cafcb4f22081/journal adeb4cfccb539c5bc6df4d50986ac6aad11cb8216d39a4596175734ebfe03430/test3937ee9d01707ae2f307478f02f8d815cd4a88ec4cb3d8c8848588530e923345. Scanner는 cursor 앞 기록도 plain/bounded/exact parser로 검증하고 Root→Doc/current/catalog/preflight/handoff 경계는 기존 구현 그대로다. Config/log/schema/public API 변경 없음. Source index는 실행 종료 후 문서만 갱신했다.
- Native 영향 gate: 기존 debug target 재사용, document authoring/mutation/attachment/projection/repair/backup recovery/restore roundtrip7suites를 --no-fail-fast/serial로 실행한다. QuickCapture 성능 fixture는 이번 restore discovery 경로를 호출하지 않으며 task022의 source-scoped278ms를 변경 후 전체 제품 인증으로 확대하지 않는다. Phase1/4 최종 full·성능 gate는 별도 미완료다.
- Native53714 시작: `/tmp/cabinet-restore-discovery-native.log`, 위7suites/serial/--no-fail-fast, adapter tree aedce8df7b610760a5cc2c6337de4a4f5db0826128a20bf5e5e5e8669e8fd357/Native f1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1. Core/Cargo manifest는 task022 종료 이후 변경 없음. Source/test 고정, 종료 전 Native PASS/작업 완료 아님.
- 다음: pending/claimed discovery의 stale-prefix를 별도 실제 RED부터 확인한다. Query/index budgets 및 전체 fairness/allocation/최종 Phase1 gate는 미완료로 유지한다.
