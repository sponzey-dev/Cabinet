# 작업 063: P1 release-evidence documentation correction
Status: Completed

## 목표와 범위
- [ ] README와 PROJECT에서 오래된 source fingerprint/925-test evidence를 current release claim으로 오인하지 않게 한다.
- [ ] 현재 재검증된 Rust, TypeScript/assets, unsigned package smoke와 아직 남은 packaged UI/clean-data evidence를 정확히 구분한다.
- 제외: 새 release fingerprint 산정, package UI 실행, 라이선스 결정, 제품 동작 변경.

## 방법 선택
- 현재 순간: P1 release gates 일부는 current source에서 재실행됐지만 README/PROJECT는 2026-07-27의 925/925와 이전 fingerprint를 현재형으로 주장한다.
- 대상 언어·실행 단위: Markdown release-evidence documentation.
- 지배적 위험: historical evidence를 current fingerprint evidence로 오표시해 P1 selection/license gate와 별개인 release readiness도 과장하는 것.
- 선택한 방법론·패턴: documentation correction; historical receipt는 보존하되 current verified command와 unverified gate를 명시적으로 분리한다.
- 검증 근거·종료 기준: 해당 heading의 stale current-language가 제거되고, command/result/remaining evidence가 source와 task062에 일치하며 links/format checks pass한다.

## 검증
- [x] RED: README/PROJECT labelled 2026-07-27's 925/925 and two older fingerprints as current although current source has 928 TypeScript tests and later recovery changes.
- [x] GREEN: historical evidence is preserved but explicitly dated; current retained Rust, TypeScript/assets, unsigned package and binary smoke evidence is separated from unrerun UI/clean-data gates.
- [ ] REFACTOR: not applicable.
- [x] DOCS: README.md, PROJECT.md.
- [x] REVIEW: date, command, license and scope wording now distinguish current evidence from historical evidence; targeted `git diff --check` passes.

## 결과
- 변경: release-evidence wording no longer treats a prior fingerprint as current, and does not equate local package smoke with signed/server release evidence.
- 테스트: documentation evidence check and targeted `git diff --check` -> PASS.
- 문서: README.md, PROJECT.md updated.
- 위험/다음: current automated packaged WebView, clean app-data/rebuild and actual input-matrix evidence remain uncollected; owner license decision and final engine selection remain blocked.
