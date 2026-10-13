# 작업 012: Current-artifact packaged UI initial/restart rehearsal
Status: Completed

## 목표와 범위
- [x] fresh unsigned arm64 app에서 clean temporary profile packaged UI initial smoke를 실행했다.
- [x] initial/restart output이 existing content-safe evidence contract의 필수 journey/readback fields를 만족하지 못한 failure evidence를 확정했다.
- 제외: UI feature 변경, manual GUI acceptance, REST smoke 재구현과 historical fingerprint 재사용.

## 방법 선택
- 현재 순간: UI/restart parser와 Tauri contract는 존재하지만 current fresh artifact의 automation evidence는 task009/010 receipt와 별도다.
- 대상 언어·실행 단위: packaged macOS app process, temporary app-data profile, existing TypeScript/Rust evidence contracts.
- 지배적 위험: automatic WebView smoke가 GUI approval을 대체하거나 stale app/process output을 current evidence로 오인하는 것.
- 선택한 방법론·패턴: rehearsal; target-qualified app with bounded temporary profile and existing fail-closed parser.
- 검증 근거·종료 기준: initial/restart commands both exit zero, parsed fields pass, and profile is cleaned; failure becomes evidence rather than sleep-based retry.

## 검증
- [x] RED: Not applicable: existing packaged workflow is exercised against a new artifact, not changed.
- [x] GREEN: initial smoke가 `BackupCreate` failure stage에서 멈췄고 backup package filesystem output은 생성됨을 확인했다. restart와 evidence parser는 실행하지 않았다.
- [ ] REFACTOR: Not required: evidence-only task.
- [ ] DOCS: Not required: responsibility unchanged.
- [ ] REVIEW: temporary profile only; no actual `/Applications`, Gatekeeper, user data, secret or raw stdout persistence.

## 결과
- 변경: None: current-artifact failure evidence only
- 테스트: initial smoke FAIL (`PHASE012_PACKAGED_UI_BACKUP_CREATE_FAILED`, stage `backupCreate`)
- 문서: Not required
- 위험/다음: profile은 삭제했다. task013에서 backup completion→UI catalog reflection race/failure를 reproducing test로 진단·수정한다; same-artifact receipt integration and human GUI acceptance remain separate.
