# 작업 010: Read-only DMG app identity probe
Status: Completed

## 목표와 범위
- [x] fresh DMG를 read-only로 mount하여 내부 `Sponzey Cabinet.app`의 logical bundle digest가 build output app과 같은지 검증한다.
- [x] mount/detach/cleanup failure와 DMG 내부 app 누락·불일치를 stable error로 fail-closed 처리한다.
- 제외: `/Applications` install, Gatekeeper 변경, DMG UI/GUI acceptance와 byte-for-byte DMG reproducibility claim.

## 방법 선택
- 현재 순간: runner receipt는 app/DMG를 각각 digest하지만 DMG 내부 app이 fresh app과 같은지는 아직 증명하지 않는다.
- 대상 언어·실행 단위: Node release-tooling boundary, injected DMG command executor, macOS `hdiutil` read-only probe.
- 지배적 위험: DMG를 mount하지 않은 채 app/DMG fingerprint만으로 package content identity를 과장하는 것.
- 선택한 방법론·패턴: TDD; injected attach/detach fake plus actual no-write macOS mount rehearsal.
- 검증 근거·종료 기준: mismatch/missing fixture가 fail하고 build CLI가 actual DMG app equality evidence 뒤에 receipt를 출력한다.

## 검증
- [x] RED: DMG identity verifier export 부재와 mismatch contract를 failing Node test로 재현했다.
- [x] GREEN: temporary mountpoint, read-only attach, logical bundle compare, detach/cleanup을 구현해 focused test와 actual fresh-artifact probe를 통과시켰다.
- [x] REFACTOR: app/DMG path constants와 stable failure precedence를 runner에 국한하고 재검증했다.
- [x] DOCS: `scripts/source.md`와 desktop tests index의 DMG verification boundary를 동기화했다.
- [x] REVIEW: attach가 `-readonly -nobrowse`이고 mountpoint가 temp이며 receipt·output에 mount path/content를 포함하지 않음을 확인했다.

## 결과
- 변경: read-only DMG attach/detach verifier, build receipt post-verification marker, fixture contracts
- 테스트: Node contracts PASS (11); actual fresh-artifact `hdiutil` identity probe PASS; Node syntax PASS
- 문서: `scripts/source.md`, `apps/desktop/tests/source.md`
- 위험/다음: desktop startup migration authority 검증은 task011에 남는다.
