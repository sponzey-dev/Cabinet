# 작업 005: Generated macOS bundle metadata contract
Status: Completed

## 목표와 범위
- [x] fresh runner가 generated Info.plist의 identifier, executable, version/build, minimum macOS와 app package type을 검증한다.
- [x] signed bundle 또는 metadata mismatch는 path-free stable error로 receipt 발행 전에 거부한다.
- 제외: app icon 제작·승인, entitlement policy, DMG 설치/GUI와 package feature smoke.

## 방법 선택
- 현재 순간: config와 manual probe는 metadata를 확인했지만 runner 자체는 wrong bundle metadata에도 receipt를 만들 수 있다.
- 대상 언어·실행 단위: Node release runner의 XML plist adapter와 fixture-backed Node contract test.
- 지배적 위험: XML parsing이 bundle metadata를 느슨하게 받거나 signing artifact를 unsigned RC로 오인하는 것.
- 선택한 방법론·패턴: TDD; fixed-key bounded plist reader and fail-closed package inspection.
- 검증 근거·종료 기준: valid generated-like plist만 receipt를 만들고 one-field mismatch/signature fixture는 stable code로 실패한다.

## 검증
- [x] RED: wrong Info.plist version fixture가 기존 runner receipt를 통과함을 재현했다.
- [x] GREEN: metadata mismatch와 `_CodeSignature` fixture가 stable code로 거부되고 focused tests가 통과한다 (6).
- [x] REFACTOR: expected metadata constants와 bounded plist reader를 runner에 단일화했다.
- [x] DOCS: `scripts/source.md` package metadata responsibility를 동기화했다.
- [x] REVIEW: fixed XML key/string contract만 읽고 receipt에는 metadata source path/content를 남기지 않음을 확인했다.

## 결과
- 변경: generated Info.plist/signature fail-closed inspection
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/unsigned_macos_release_runner_tests.ts` -> PASS (6); fresh Tauri build -> PASS
- 문서: `scripts/source.md` 갱신
- 위험/다음: app icon absence는 이 metadata contract가 해결하지 않으며 승인 task로 남긴다. CSP/capability baseline이 다음이다.
