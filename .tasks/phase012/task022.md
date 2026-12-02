# 작업 022: Release icon source qualification
Status: Completed

## 목표와 범위
- [x] 사용자 제공 또는 명시적으로 승인한 release icon source를 bundle input으로 확정한다.
- [x] macOS bundle icon metadata와 generated `.app` icon payload의 positive/negative contract를 추가한다.
- 제외: generic icon 유지, 무단 asset 생성·선택, 제품 UI redesign, non-macOS icon release.

## 방법 선택
- 현재 순간: 사용자가 `sponzey-cabinet-icon-v1` 시안을 release icon으로 명시 확정했다. 1254×1254 alpha PNG 원본에서 macOS `.icns` bundle input을 만들고 Tauri configuration이 그 input만 사용한다.
- 대상 언어·실행 단위: repository asset inventory, Tauri bundle configuration, release config/package contracts.
- 지배적 위험: generic 또는 임의 생성 asset을 승인 icon으로 표시하거나 source image와 generated macOS icon payload를 혼동하는 것.
- 선택한 방법론·패턴: characterization 후 user-approved source만 TDD로 bundle boundary에 연결한다.
- 검증 근거·종료 기준: source approval evidence, config contract, fresh `.app` metadata/payload positive and missing/wrong-icon negative test.

## 검증
- [x] RED: current config/bundle has no approved icon contract를 확정했다. tracked candidate 0개, generated app icon payload 0개다.
- [x] GREEN: approved source를 macOS bundle icon으로 생성하고 fresh package에서 검증한다.
- [x] REFACTOR: source formats와 generated payload 책임을 tooling boundary로 분리한다.
- [x] DOCS: affected source indexes를 동기화했다. Phase 5 public release docs는 clean-machine GUI evidence 뒤에 갱신한다.
- [x] REVIEW: asset provenance와 user approval을 기록하고 generic fallback을 release pass로 표시하지 않는다.

## 결과
- 변경: 사용자 확정 PNG 원본과 macOS `.icns`를 `apps/desktop/src-tauri/icons/`에 추가하고 `tauri.conf.json`의 bundle icon으로 연결했다. fresh runner는 `CFBundleIconFile`과 non-empty icon payload를 함께 검증한다.
- 테스트: RED로 누락 icon metadata와 payload를 확인했다. GREEN으로 focused Node 15/15, Rust bundle-config 1/1, `node scripts/build_unsigned_macos_release.mjs`를 통과했다. 생성 `.app`의 `CFBundleIconFile=sponzey-cabinet-icon-v1.icns`와 동일한 2,068,877-byte macOS icon resource를 직접 확인했다.
- 문서: task/plan/state 및 `scripts/source.md`, desktop Tauri/test source indexes 동기화 완료.
- 위험/다음: 승인 icon 자동 gate는 완료됐다. RC 완료 전에는 개발 도구 없는 clean macOS 26 arm64의 DMG→Applications 실제 GUI evidence가 남아 있다.
