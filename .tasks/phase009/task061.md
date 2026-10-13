# 작업 061: P1 macOS package smoke preflight
Status: Completed

## 목표와 범위
- [ ] 현재 macOS package runner와 `cargo-tauri` 실행 가능 여부를 확인하고, P1 package-smoke gate를 실행하거나 정확한 외부 선행 조건을 기록한다.
- 제외: 도구 설치, 배포, 라이선스 변경, package 설정 변경.

## 방법 선택
- 현재 순간: retained Rust workspace gate는 통과했지만 P1 release evidence에는 current package runner의 macOS smoke가 남아 있다.
- 지배적 위험: 오래된 runner를 사용하거나 미설치 도구를 성공으로 가정해 package evidence를 오표시하는 것.
- 선택한 방법론·패턴: repository package scripts/config와 local command availability를 read-only로 확인한 뒤, 명시된 runner만 실행한다.
- 검증 근거·종료 기준: runner와 prerequisite가 모두 있으면 smoke 결과를 retained exit로 남긴다. 없으면 정확한 missing prerequisite만 Blocked로 기록하며 설치나 설정 변경은 하지 않는다.

## 검증
- [x] RED: `cargo tauri` plugin은 없지만 checked-in local `node_modules/.bin/tauri` (`tauri-cli 2.11.3`)가 current runner임을 확인했다.
- [x] GREEN: `apps/desktop`에서 `../../node_modules/.bin/tauri build --bundles app --no-sign` -> PASS (exit 0), macOS `Sponzey Cabinet.app`을 생성했다.
- [x] REVIEW: packaged binary의 `--packaged-smoke` -> PASS (exit 0): `index.html`, `app.bundle.js`, `styles.css`가 확인되고 `node_runtime_required=false`다.

## 결과
- 변경: 없음.
- 테스트: retained `/tmp/cabinet-task061-tauri-build.log` 및 `/tmp/cabinet-task061-packaged-smoke.log` 모두 exit 0.
- 위험/다음: unsigned local smoke만 완료했다. 서명·공증·배포는 승인된 현재 범위 밖이며, owner license 결정과 최종 candidate selection은 task059에서 별도로 남아 있다.
