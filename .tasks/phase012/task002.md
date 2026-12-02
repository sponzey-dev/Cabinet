# 작업 002: Fresh unsigned macOS build runner contract
Status: Completed

## 목표와 범위
- [x] release runner가 project-local Tauri CLI의 arm64 unsigned app+dmg build command를 정확히 구성한다.
- [x] runner가 build 전 artifact를 정리하고 fresh `.app`·`.dmg`가 아니면 receipt 발행을 거부한다.
- 제외: 실제 full Tauri build 실행, DMG GUI 설치, icon 승인과 package smoke journey 확장.

## 방법 선택
- 현재 순간: 기존 REST package script는 기존 app binary를 비교할 뿐 full Tauri build나 DMG freshness를 소유하지 않는다.
- 대상 언어·실행 단위: Node release-tooling module, shell-free CLI wrapper, desktop Node contract test.
- 지배적 위험: test가 실제 `target` output을 지우거나, stale artifact를 새 package evidence로 잘못 받는 것.
- 선택한 방법론·패턴: TDD; injected filesystem/process boundary와 fail-closed artifact inspector.
- 검증 근거·종료 기준: RED contract가 old script에 없는 command/freshness behavior를 요구하고, pure/injected test가 no pre-existing artifact reuse를 확인한다.

## 검증
- [x] RED: module 부재로 command/freshness contract가 실패했다.
- [x] GREEN: runner와 focused Node test가 통과한다 (3).
- [x] REFACTOR: injected executor와 filesystem inspection을 release-tooling boundary로 유지하고 재검증한다.
- [x] DOCS: `scripts/source.md`와 Tauri source index를 동기화한다.
- [x] REVIEW: target 하위 `macos`/`dmg` output만 정리하고 receipt에 절대 경로를 넣지 않음을 확인했다.

## 결과
- 변경: fresh build runner/CLI, Node contract test, scripts source index
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/unsigned_macos_release_runner_tests.ts` -> PASS (3)
- 문서: `scripts/source.md` 추가
- 위험/다음: 실제 full build는 runner implementation을 검증하는 다음 task다. app icon approval은 여전히 필요하다.
