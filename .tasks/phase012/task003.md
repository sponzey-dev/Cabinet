# 작업 003: Real fresh macOS artifact build and metadata probe
Status: Completed

## 목표와 범위
- [x] fresh runner로 unsigned arm64 `.app`과 `.dmg`를 실제 생성한다.
- [x] 생성 bundle의 executable architecture와 Info.plist version/minimum macOS metadata를 검증한다.
- 제외: `/Applications` 설치, Gatekeeper 우회, 사용자 GUI 승인, icon 승인과 packaged functional smoke.

## 방법 선택
- 현재 순간: task002 runner는 injected contract만 통과했으며 actual Tauri schema·host bundle behavior는 아직 직접 증명되지 않았다.
- 대상 언어·실행 단위: project-local Tauri CLI, generated macOS bundle/DMG와 read-only metadata probe.
- 지배적 위험: build output cleanup 실패, Tauri schema/host tool failure, 또는 metadata가 config와 다르게 생성되는 것.
- 선택한 방법론·패턴: rehearsal; fixed command/receipt followed by read-only artifact inspection.
- 검증 근거·종료 기준: runner exit 0, path-free receipt, `file` arm64 result, Info.plist bundle version/minimum OS 결과가 task001 contract와 일치한다.

## 검증
- [x] RED: cross-target output을 `target/release`로 가정한 runner가 `RELEASE_APP_BUNDLE_MISSING`으로 실패했고, target-aware test가 이를 재현했다.
- [x] GREEN: actual full build와 generated artifact probe가 통과했다.
- [x] REFACTOR: target-qualified bundle path를 command target 상수로 단일화했다.
- [x] DOCS: Not required: source responsibility 변경 없음.
- [x] REVIEW: `--no-sign`, arm64 Mach-O, identifier/version/build/minimum OS와 UDZO DMG를 확인했다.

## 결과
- 변경: cross-target Tauri bundle output inspection correction
- 테스트: Node runner contract PASS (3); `node scripts/build_unsigned_macos_release.mjs` -> PASS
- 문서: Not required: generated build evidence only
- 위험/다음: build가 통과해도 app icon 승인과 clean-machine GUI evidence는 대체하지 않는다. source provenance receipt는 별도 task다.
