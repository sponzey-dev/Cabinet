# 작업 070: DMG 검증까지 package 교체 보존 경계 연결
Status: Completed

## 목표
- [x] Phase4/A4·스킬 package 교체 규칙: CLI의 DMG identity/receipt readback을 이전 artifacts cleanup 전에 연결했다. Mismatch/mount/detach/검증 중 drift는 typed 실패+이전 bytes 복원, matching success는 동일 receipt 검증 뒤 cleanup을 확인했다. 실제 최신 package 실행은 별도 인수다.
- 인수 기준: synthetic 기존 app/DMG→fresh 구조-valid 결과→DMG mismatch/mount 실패/검증 중 source 또는 artifact drift는 typed 실패+이전 bytes 보존. 정상 matching DMG는 동일 receipt identity readback 후 이전 staging 없음. CLI가 이 경계를 항상 사용하는지 검사한다.

## 범위
- 예상 변경: `scripts/unsigned_macos_release_runner.mjs`의 기존 transaction과 purpose-specific DMG command executor 주입, `scripts/build_unsigned_macos_release.mjs` 직접 호출, existing runner tests와 직접 source index.
- 기존 structural-only 호출/receipt 모양·unsigned/arm64·직렬/offline build 옵션 유지. 범용 callback이나 새 서비스 API를 만들지 않는다.
- 제외: 실제 package build/GUI/signing/OS 설정. Detach 실패 뒤 mounted tree recursive cleanup의 독립 안전성 문제는 후속 한 작업에서 RED로 확인하며 실제 package 실행 전에 마감한다.

## 검증
- [x] RED: actual exit1/34PASS1FAIL/0skip, DMG mismatch test의 `Missing expected rejection`. `/tmp/cabinet-release-dmg-transaction-red.log`. 기존 runner가 DMG command executor를 사용하지 않고 성공했다.
- [x] GREEN: actual DMG verifier를 staging commit 전에 연결. Direct runner42+probe/notice36=78PASS/0skip/exit0, `/tmp/cabinet-release-dmg-transaction-consumers-final.log`. Mount/mismatch/detach/source/app/DMG drift는 이전 executable/Info.plist/notices/DMG 복원·새 결과/staging 부재를 확인했고 matching 정상 commit과 CLI 연결을 확인했다.
- [x] REVIEW: 기존 structural-only 호출/receipt·build args·stage ownership/rollback 유지. 예상 tooling/CLI/test/두 index 경계만 변경. 전체 TS session47735 exit0/1116PASS/0FAIL/0skip/40.962s, `/tmp/cabinet-release-dmg-transaction-full-ts.log`. Source 전·후87825e596af895a74f51171992c5062e6ec207392fa3a4e45776859354f0b06b/1444files 동일. `git diff --check` PASS. 실제 package/mount 변경 없음.

## 결과
- 선행: task069 Rust2677PASS/TS1108PASS/exit0·source8322a100…/1444files. 이후 tooling 변경은 전체 TS를 다시 실행하고 Rust runtime 재사용 여부를 직접 의존 관계로 명시한다.
- 자원: fixed target/debug/release/arm64 release만 재사용. Tests는 소유 synthetic tmp만 생성/정리. 이전 실제 app/DMG는 build 검증 전 보존.
- 변경: purpose-specific optional `executeDmg` 검증을 runner의 verified/staging cleanup 이전에 연결했다. 실제 CLI는 이를 항상 주입하며 중복 외부 검증 호출은 제거했다. 기존 structural-only 호출과 receipt 모양은 유지하고 deep DMG 뒤 source/app/DMG receipt readback을 수행한다.
- 테스트: 최소 구현 뒤 집중35PASS/0FAIL/0skip/actual exit0, `/tmp/cabinet-release-dmg-transaction-green.log`. DMG mismatch가 실패하며 이전 executable/Info.plist/DMG bytes 복원·새 DMG와 staging 부재를 확인했다. 실제 package/mount 실행 없음.
- 추가 실패 보존: 경계 추가 실행38PASS/4FAIL(`/tmp/cabinet-release-dmg-transaction-boundaries.log`), 직접 소비자74PASS/4FAIL(`/tmp/cabinet-release-dmg-transaction-consumers.log`)에서 새 readback 호출의 경로/검증 완료 receipt 인자가 누락된 실제 구현 오류를 확인했다. 기존 validator를 약화하지 않고 DMG 성공 뒤 정확한 app/DMG 경로와 `dmgAppVerified:true`를 전달해 최종78PASS를 확인했다.
- 재사용: task069 Rust2677PASS는 변경 없는 Rust/domain/usecase/manifest 기능 근거로 승계한다. 이번 변경은 release mjs·직접 TS test/index뿐이며 Rust build.rs는 기본 icon 생성과 `tauri_build::build()`를 수행하고 변경한 release runner/CLI를 호출하지 않는다. 이를 변경 후 Rust 전체 재실행으로 주장하지 않는다. 최신 artifact는 다음 실제 build로 검증한다.
- 다음: task071 detach 실패 정리 안전성을 마감한 뒤 최신 package 인수. 전체 A4 미완료.
