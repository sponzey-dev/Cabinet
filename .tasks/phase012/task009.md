# 작업 009: Fresh artifact packaged local REST smoke
Status: Completed

## 목표와 범위
- [x] REST package smoke가 fresh unsigned macOS build 직후의 `aarch64-apple-darwin` `.app`만 실행한다.
- [x] stale output, 별도 source hash, 경로·token·profile 유출 없이 build receipt와 REST probe를 한 실행 순서로 남긴다.
- 제외: DMG mount/extract 검증, GUI smoke, REST product API와 release documentation 갱신.

## 방법 선택
- 현재 순간: fresh runner는 cross-target app/DMG receipt를 만들지만 기존 shell script는 `target/release`와 독립 fingerprint를 사용한다.
- 대상 언어·실행 단위: POSIX release smoke shell boundary와 Node static contract test.
- 지배적 위험: stale package를 현재 source RC evidence로 잘못 실행하거나 build receipt와 probe artifact가 분리되는 것.
- 선택한 방법론·패턴: TDD; script-characterization test 후 sequential fresh-build → exact packaged executable probe.
- 검증 근거·종료 기준: static test가 old path/independent hash를 거부하고 fresh build+temporary profile REST smoke가 passed receipt를 출력한다.

## 검증
- [x] RED: old script가 fresh runner invocation·target-qualified path·receipt-safe output contract를 충족하지 못함을 test로 재현했다.
- [x] GREEN: fresh build 후 app/release executable identity 확인과 temporary-profile REST probe를 구현하고 focused Node test를 통과했다 (7).
- [x] REFACTOR: receipt-safe constants와 cleanup만 유지하고 focused test를 재실행했다.
- [x] DOCS: `scripts/source.md`의 package smoke 책임을 fresh build/probe 경계로 갱신했고 tests source index를 추가했다.
- [x] REVIEW: runner만 target macOS/DMG output을 지우며 script가 endpoint/bearer/profile/absolute path·독립 hash를 출력하지 않음을 확인했다.

## 결과
- 변경: fresh build invocation, target-qualified app/release identity check, temporary-profile REST probe receipt
- 테스트: Node contracts PASS (7); post-build packaged binary enable/search/read/disable PASS; shell syntax PASS
- 문서: `scripts/source.md`, `apps/desktop/tests/source.md`
- 위험/다음: DMG 내부 app identity mount/extract evidence는 task010에 남는다.
