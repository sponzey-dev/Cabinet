# 작업 072: 최신 unsigned app/DMG 빌드와 identity 인수
Status: Completed

## 목표
- [x] Phase4/A4: 최신 source의 fixed arm64 unsigned app/DMG 실제 build·DMG-contained identity·현재 receipt readback을 확인했다. 최신 artifact 근거만 완료이며 실제 topology/app initial/restart는 후속 필수다.
- 인수 기준: 실제 CLI exit0, receipt의 source/file count/arm64/unsigned/app·DMG digest·dmgAppVerified 일치, read-only receipt 검증 PASS와 기존 staging 없음. 실패 시 old artifact 복원 또는 명시적 recovery이며 성공으로 보고하지 않는다.

## 범위
- 기존 `scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/task072-local-release-receipt.json` 실행과 기존 receipt verifier만 사용. 새 receipt는 wx로 생성하고 fixed `target/aarch64-apple-darwin/release/bundle` app/DMG를 교체한다.
- Cargo locked/offline -j1·자체 GUI 중첩 금지. 이전 결과는 task070 transaction이 새 DMG 검증/receipt readback 전까지 staging에 보존한다.
- 제외: signing/notarization/최종 RC/타 컴퓨터/실사용 profile/MCP. Actual topology와 app initial/restart는 이후 필수 작업이며 빌드 PASS로 대체하지 않는다.

## 검증
- [x] 기준선: macos/dmg plain directories·앱1/DMG+support3 entries, 이전 recovery staging/새 receipt 없음. Synthetic DMG mountpoint0. Sourcebb3487c739e402d1045acedcfd4202896eba76bd0962dcec362d818d7c257733/1444files. Old artifacts는 최신 증거가 아니다.
- [x] BUILD: session28066 actual exit0, `/tmp/cabinet-latest-unsigned-release-build.log`의 `unsigned_macos_release=passed`와 fresh app/DMG bundling 확인. Cargo release2m32s. Notice generation/build 전·후 sourcebb3487c739e402d1045acedcfd4202896eba76bd0962dcec362d818d7c257733/1444files 동일. Unsigned arm64/bundle1.0.0/label1.0.0-rc.1/macOS minimum26.0. 기존 unused freshness warning은 보존하고 off-scope 수정하지 않았다.
- [x] READBACK: `.tasks/task072-local-release-receipt.json` mode0600, dmgAppVerified=true; 실제 readonly hdiutil 검증 후 현재 `verifyUnsignedMacosArtifactReceipt` exit0, `/tmp/cabinet-latest-unsigned-release-readback.log`. App cd364deacb2800c640d17c7aea61abd5ed267a7535f75b9341a2c1a0a12ad9bd, DMG634d1b95af795951c44bc5e3d32881b2184a1ed5a2b101a024bda22c0fe856c2. Recovery staging 없음·synthetic mountpoint0·hdiutil info의 소유 verification/release DMG mount0. 이전 release 산출물은 새 DMG 검증/readback 뒤 staging과 함께 정리됐다. Fixed Debug/Release 구분은 유지한다. `git diff --check` PASS.

## 결과
- 선행: task069 Rust2677PASS/TS1108PASS·분류15, task070 DMG transaction, task071 안전 cleanup·직접81/전체TS1119PASS. Runtime/manifest 변경 없음. 빌드 시작 전 sourcebb3487c7…/1444files.
- 자원: 기존 debug/release/arm64 release 재사용. 실제 app/DMG만 fixed 위치에서 교체하며 새 timestamp binary/output tree를 만들지 않는다. 예외 smoke profiles는 전체 A4 뒤 정리한다.
- 실행: 실제 `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/task072-local-release-receipt.json` session28066 시작, `/tmp/cabinet-latest-unsigned-release-build.log`. 실제 terminal/receipt/source 확인 전까지 PASS로 기록하지 않는다. Runtime source 수정·자체 GUI 중첩 없음.
- 실행 확인: 자체Cargo69024/parent69023은 프로젝트 src-tauri cwd에서 `build --locked --offline -j1 --bins --features tauri/custom-protocol --release --target aarch64-apple-darwin`으로 실행 중이며 rustc child69342→71343 진행을 확인했다. 별도 parent71061의 외부 Cargo는 변경/종료하지 않았다. 빈 buffered log로 성공을 판정하지 않는다.
- 최종 판정: build/DMG identity/receipt readback·자원 전환 PASS로 task072 Completed. 위 live 관측은 종료 전 상태다. 서명·공증/host 안정성·clean machine/사람 GUI/최신 앱 흐름 인증으로 확대하지 않는다.
- 다음: task073 같은 receipt의 실제 packaged topology scale gate. 이후 initial/restart/삭제 복구·문서 인수. A4 전체 미완료.
