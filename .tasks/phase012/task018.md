# 작업 018: Unsigned package content allowlist gate
Status: Completed

## 목표와 범위
- [x] fresh unsigned `.app`과 mounted DMG app의 unexpected executable/library content를 fail-closed로 거부한다.
- [x] expected package identity checks와 content gate가 same artifact를 확인하게 한다.
- 제외: signing/notarization, third-party license notice generation, runtime capability 확대, user profile or application install mutation.

## 방법 선택
- 현재 순간: release runner는 unsigned metadata·main executable·DMG logical identity를 확인하지만 unexpected executable/library allowlist가 없다.
- 대상 언어·실행 단위: Node release runner and its synthetic filesystem/unit contracts; read-only fresh package artifact verification.
- 지배적 위험: normal Tauri runtime payload를 임의로 차단하거나 DMG contents를 built `.app`와 독립적으로 검사해 artifact identity를 잃는 것.
- 선택한 방법론·패턴: TDD; consumer-owned bounded allowlist for executable/library classes, then reuse the same verifier for built app and mounted DMG.
- 검증 근거·종료 기준: synthetic unexpected payload fails before implementation; expected app/DMG payloads pass and current fresh artifact remains valid.

## 검증
- [x] RED: synthetic unexpected executable and dynamic-library payloads were accepted by the current runner.
- [x] GREEN: content verifier and runner tests pass (12); fresh unsigned app/DMG build passes.
- [x] REFACTOR: built app content is verified once; mounted DMG inherits the same contract through existing logical bundle identity validation.
- [x] DOCS: `scripts/source.md`, `apps/desktop/tests/source.md` reflect the gate.
- [x] REVIEW: verifier emits only stable error codes and the existing dirty worktree was untouched.

## 결과
- 변경: fail-closed executable/library package-content verifier in unsigned release runner
- 테스트: `unsigned_macos_release_runner_tests.ts` PASS (12); fresh unsigned release build PASS
- 문서: `scripts/source.md`, `apps/desktop/tests/source.md`
- 위험/다음: third-party dependency/license notice gate remains separately scoped.
