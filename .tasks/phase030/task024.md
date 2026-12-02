# 작업 024: Pending restore startup discovery의 stale-prefix
Status: Completed

## 목표
- [x] Phase1B/A1: RecoveryRequired restore prefix가 더 이상 current/previous pointer가 아닐 때, 뒤의 current/previous-authoritative pending restore를 limit1 fresh startup이 복구한다.
- 인수 기준: exact journal+version/current fixture, stale→pending 현재 후보; 뒤의 pending이 previous projection으로 복구·handoff되고 history append 없음. Stale operation/current 무단 mutation 없음. Root→Doc/exact identity/asset preflight 유지.

## 범위
- 먼저 local_restore_projection_recovery_runtime_tests.rs의 RED. 확인되면 journal private pending page와 해당 runtime pending 소비만 수정한다.
- Public prefix/schema/restore primary commit/삭제/UI/API/MCP 변경 없음. Busy/unknown은 budget 소비; 확인된 stale만 budget에서 제외한다.
- Claimed prefix/여러 actionable 또는 Busy prefix의 공정성/전체 directory allocation/index budgets는 독립 감사 항목이다. 이 task 완료로 전체 discovery 완료를 주장하지 않는다.

## 검증
- [x] RED: leased stale pending prefix 때문에 뒤 pending repair가 누락됨.
- [x] GREEN/REVIEW: pending previous/current repair, handoff 실패/fresh retry, stale journal/history 보존, corrupt/missing/Busy/deleted authority 직접 suites.
- [x] Native restore/attachment/projection/backup 영향 gate terminal/source 일치.

## 결과
- Native18684 terminal exit0/132PASS/7summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-pending-restore-discovery-native.log`. 시작/종료 adapter3be15a40b9b421193abb72a609c4155b3b37a90027fef1a563a4db78339e1bfe/Native f1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1/Cargo manifest fa146d4d/lock73e5f339 일치. Direct REVIEW64PASS와 함께 pending stale-prefix 계약만 scoped 완료. 전체Phase1/삭제 gate는 미완료, 새artifact/container/자동commit 없음, git diff --check PASS.
- Compile 대기 진단: own rustc25103을2초/10ms sample한60977은 terminal exit0. `/tmp/cabinet-pending-restore-native-compiler.sample.txt`는170samples의 compiler metadata→load_dylib→dlopen/dyld disk loader→fcntl 대기를 보여 준다. Main은 worker join 대기였으며 compiler 이후 실제 Native suites로 진행했다. Application test deadlock 또는 제품 성능 실패 원인으로 확대하지 않는다. 정확한 OS 대기 원인은 미확인; foreign process/시스템 보안 설정/실행 재시작 변경 없음.
- 실제 RED16035 terminal exit101/0PASS1FAIL/12filtered/0ignored: `/tmp/cabinet-pending-restore-discovery-behavior-red.log`. 실제 path-index failure→compensation 실패/current candidate→새 update→뒤 restore handoff 실패/previous compensation fixture가 완성된 뒤 expected repaired_previous1 대 actual0에서 실패했다. Guard를 제거하거나 raw journal/current를 조작하지 않았다.
- 최소 구현: private recoverable after-operation page와 pending-budget; exact live reload 뒤 Root→Doc에서 pointer가 previous/result 둘 다 아니면 stale credit 반환. 그 외 Busy/unknown/assets preflight 실패는 기존 deferred/budget 유지. Primary restore/compensation/state/schema/public prefix는 변경 없음. GREEN22342는 journal/attachment/restore3suites 실행 중이며 종료 전 PASS 아님.
- GREEN22342 terminal exit0/64PASS/3summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-pending-restore-discovery-green.log`, journal29/attachment22/restore13. Runtime953b124d/journal9d81acf6/test1aa14a99 당시 source. 이후 public prefix/Root-held pending handoff 실패→fresh retry2회·exact journal/history 보강만 추가해 REVIEW47922를 같은3suites로 실행 중이다. Production 변경 없이 검증하며 완료 전 Native 영향 gate도 남아 있다.
- REVIEW47922 terminal exit0/64PASS/3summaries/0failed·ignored·measured·filtered/warnings0: `/tmp/cabinet-pending-restore-discovery-review.log`. Pending public prefix restore-a 유지, 후속 restore-z에 Root-held failed handoff→fresh retry2회, journal2/current latest/history5 불변 PASS. 기존 corrupt/Busy/missing/deleted/newer-current와 current rollback fixture 포함. Production same953b124d/9d81acf6, source index는 종료 뒤에만 갱신했다. Config/log/state/schema/public API 변경 없음, git diff --check PASS, 신규 artifact/container 없음. Native7 영향 gate는 기존 target/serial/--no-fail-fast로 실행한다.
- 초기 RED51115 exit101은 새 fixture의 logger import 경로 오류(E0432)였으며 행동 RED가 아니다. `/tmp/cabinet-pending-restore-discovery-red.log`를 보존하고 올바른 restore_product_log 경로로 테스트만 정정한 뒤 별도 실행한다.
- RED46620 exit101/0PASS1FAIL/12filtered는 fixture 준비 단계 update가 RecoveryRequired로 거부된 결과였다. `/tmp/cabinet-pending-restore-discovery-red-fixed.log`. 정상 handoff 실패의 보상은 current를 previous로 되돌리며 failed history 뒤 update는 차단한다. Existing restart_does_not_revert_newer_current_after_failed_restore와 동일한 path-index failure/compensation failure→실제 candidate pointer→후속 update 창으로 fixture를 정정한다. 권한/guard를 완화하거나 이 준비 실패를 discovery RED로 주장하지 않는다.
- 선행: task023 REVIEW63PASS/Native132PASS 종료 후 착수. 기존 target/debug 재사용, 현재 후보는 source-only이며 실제 RED 전 결함으로 확정하지 않는다.
- Native18684 시작: `/tmp/cabinet-pending-restore-discovery-native.log`, authoring/mutation/attachment/projection/repair/backup recovery/restore roundtrip7suites, --locked/--offline/--no-fail-fast/serial/--show-output. Adapter tree3be15a40b9b421193abb72a609c4155b3b37a90027fef1a563a4db78339e1bfe/Native f1cc53da44ff5afb9d899c95a613ed7cfd88241614cddbbfa5bddb6929d5b5d1, final direct test6c3485961f56070ac54070ca5ce7fe3653c0fddedbf8e4959a96acb97c95f4f8. Covered source/test 고정; terminal/source 판정 전 PASS/완료 아님.
- 다음: claimed prepared restore stale-prefix를 별도 실제 RED부터 확인한다. Fairness/query/index 잔여 감사와 최종 전체 gate는 미완료이며 삭제 action은 비활성이다.
