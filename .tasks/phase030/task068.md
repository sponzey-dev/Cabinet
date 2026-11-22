# 작업 068: unsigned package 교체 시 기존 산출물 보존
Status: Completed

## 목표
- [x] Phase4/A4·run-development-loop 자원 규칙: fixed macos/dmg 출력 교체 전 기존 산출물을 recoverable staging에 보존한다. Build/새 구조·source identity·digest 검증 실패 시 기존 exact outputs/bytes를 복구하고 성공 시 검증 후 이전 staging을 정리한다. 미검증 실패로 기존 정상 결과를 잃거나 staging을 조용히 덮어쓰면 FAIL이다.

## 범위
- `scripts/unsigned_macos_release_runner.mjs::runFreshUnsignedMacosRelease`, 직접 `unsigned_macos_release_runner_tests.ts`와 source index/CLI 소비자. 현재 두 output directory를 build 전에 rm하는 사실을 확인했다. Public CLI/locked-offline-j1/unsigned arm64/receipt shape·fixed outputs 유지. 실제 빌드는 이 보존 계약 검증 후 수행한다.
- 기존 root namespace/redirect/동시 또는 남은 staging/recovery 실패는 명시적 error로 보존한다. 확인되지 않은 foreign path/real profile 삭제 금지. 필요한 staging은 임시 전환 용도이며 검증 후 정리한다.
- 제외: app runtime/단축키/OS·signing/notarization·새 product API·다른 컴퓨터. Structural receipt 검증과 실제 DMG identity/app acceptance를 구분하며 후자는 계속 후속 필수다.

## 검증
- [x] RED: 기존 outputs를 build 중 분리하고 replacement 없음 실패 뒤 exact executable/Info.plist/DMG bytes를 복구하는 요구 추가. `/tmp/cabinet-release-preservation-red.log` actual exit1/24PASS/1FAIL, 실패는 old executable ENOENT. 제품/build runner는 아직 변경하지 않았다.
- [x] GREEN: fixed private staging directory exclusive claim·plain output ancestor 검사·staging/building/verified phase와 inode identity 검사. Existing output directory rename 보존→새 구조/source/digest 검증→staging cleanup; 실패 시 generated output만 제거/old exact directory rename 복구. 모호한 복구/cleanup은 `RELEASE_BUNDLE_RECOVERY_REQUIRED`로 보존하며 다음 build를 거부한다. 이 tooling 작업은 crash/power-loss 자동 복구 인증이 아니다.
- [x] 최종 direct runner34/probe 및 REST smoke/notices37=71PASS/0skip actual exit0. 기존 public args/receipt/unsigned/arm64/offline-j1 계약 유지. Source index 업데이트 및 `git diff --check` PASS.

## 결과
- 선행: task067 presentation3/direct62PASS·p950.589/4.526ms<300, source111baa12f2ea8fa5d8655c43452e9b0abb71fc41ab303acb828083b72f519142/1444files 동일. Package latest identity/restart는 미실행.
- 자원: fixed target/arm64 release bundle 재사용; 실제 기존 bundle은 읽기 확인만, RED/GREEN은 격리 synthetic fixtures. Package profile 보존 예외는 A4 뒤 정리.
- 검증: `/tmp/cabinet-release-preservation-red.log`24PASS/1FAIL→initial GREEN 시 empty-stage rm EISDIR로 실패→empty rmdir 보완 뒤 `/tmp/cabinet-release-preservation-green.log`25PASS. Boundary 첫 실행은 test expected code 오기로31PASS/1FAIL→기존 FORMAT_INVALID 코드로 정정→parent/concurrent/stage identity 추가. 최종 `/tmp/cabinet-release-preservation-final.log`71PASS/0skip/exit0. Source 전·후8322a100cedd4a15af2ce03885f85ba327d55e219c1aa6daa6b9e7247f71fe9b/1444files 동일. Host macOS27.0.1 arm64/Node26.0.0 serial. 변경은 runner/직접 test 및 두 source indices뿐이다. 격리 fixture finally cleanup이며 실제 기존 app/DMG는 변경하지 않았다.
- 다음: task069 최신 전체 기능 회귀 및 제외 항목 대조 후 실제 unsigned package/topology/initial-restart·문서/자원 인수. A4 전체 미완료.
