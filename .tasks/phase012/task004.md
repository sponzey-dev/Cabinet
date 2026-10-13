# 작업 004: Release input provenance receipt
Status: Completed

## 목표와 범위
- [x] receipt가 desktop/common handwritten source, config, lockfile, build script 입력의 order-independent fingerprint와 file count를 가진다.
- [x] generated `target`, `dist`, `node_modules`는 receipt input에서 제외되고 절대 source path는 노출되지 않는다.
- 제외: byte-for-byte artifact reproducibility claim, release documentation closeout, third-party license inventory.

## 방법 선택
- 현재 순간: task003 receipt는 fresh app/DMG digest만 가지며 source/config input set의 provenance가 없다.
- 대상 언어·실행 단위: Node release runner input collector와 Node contract test fixture.
- 지배적 위험: generated output을 source로 포함하거나 source path/content를 receipt에 유출하는 것.
- 선택한 방법론·패턴: TDD; allowlisted source roots와 framed SHA-256 manifest.
- 검증 근거·종료 기준: content change는 digest를 바꾸고 generated-output change는 바꾸지 않으며 receipt에는 count/digest만 남는다.

## 검증
- [x] RED: source collector export 부재로 contract가 실패했다.
- [x] GREEN: collector와 runner receipt test가 통과했다 (4).
- [x] REFACTOR: source-root allowlist와 generated-directory exclusion을 release runner에 단일화했다.
- [x] DOCS: `scripts/source.md` receipt 책임을 동기화했다.
- [x] REVIEW: receipt는 digest/count만 반환하고 generated output 변경은 fingerprint에 영향을 주지 않음을 확인했다.

## 결과
- 변경: source/config input collector와 path-free receipt fields
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/unsigned_macos_release_runner_tests.ts` -> PASS (4); fresh Tauri build -> PASS
- 문서: `scripts/source.md` 갱신
- 위험/다음: app icon은 separate release identity decision으로 유지한다. generated Info.plist and package-content negative contracts가 다음이다.
