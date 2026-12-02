# 작업 021: Third-party dependency/license provenance inventory
Status: Completed

## 목표와 범위
- [x] Rust와 desktop Node dependency의 resolved third-party inventory 및 선언된 license metadata를 분리해 기록한다.
- [x] Fresh unsigned `.app`/`.dmg`에 full-text notice artifact를 포함하고 presence/format을 package-content gate로 검증한다.
- 제외: license 승인·법률 해석, repository licensing 변경, dependency upgrade/removal, artifact 재배포.

## 방법 선택
- 현재 순간: approved generator가 macOS-target Cargo 296개와 host-installed Node 230개(35개 타 플랫폼 optional package 제외)의 full-text notice를 만든다. Tauri resource map이 artifact를 `Contents/Resources`에 넣고 runner가 presence/format을 확인한다.
- 대상 언어·실행 단위: Cargo/npm manifest-lockfile metadata, Node tooling generator, Tauri bundle resource configuration, release package receipt/content gate.
- 지배적 위험: repository 자체 license와 third-party dependency license를 혼동하거나, metadata 누락을 임의의 승인으로 해석하는 것.
- 선택한 방법론·패턴: TDD; deterministic generator가 package-local full text만 취합하며 target에 설치되지 않은 optional Node package는 제외하고, missing/unsafe evidence는 fail-closed 한다.
- 검증 근거·종료 기준: focused Node/Rust contracts와 fresh unsigned app/DMG가 notice artifact를 포함하고 missing/malformed payload를 거부한다.

## 검증
- [x] RED: missing generator module, missing `bundle.resources`, missing notice package assertion을 focused Node/Rust tests에서 확인했다.
- [x] GREEN: generator가 package-local license text를 full-text artifact로 만들고 Tauri resource map과 runner gate가 이를 package에 포함·검증한다. optional but uninstalled cross-platform Node binary 35개는 notice scope에서 제외한다.
- [x] REFACTOR: own file이 없는 package는 같은 license expression을 가진 installed dependency의 full text만 fallback으로 사용하고, 그 evidence도 없으면 fail-closed 한다.
- [x] DOCS: `scripts/source.md`, desktop Tauri/test source indexes를 generator/resource/release gate 책임으로 동기화했다. public release docs는 final Phase 5 evidence와 함께 갱신한다.
- [x] REVIEW: artifact에는 package path나 local root가 없고, current generator test가 이를 확인한다. license approval/compliance를 별도로 주장하지 않는다.

## 결과
- 변경: `third_party_notice_builder.mjs`, build entrypoints, Tauri resource map과 runner notice gate를 추가했다. generated `apps/desktop/resources/THIRD_PARTY_NOTICES.txt`는 git-ignored build input이다.
- 테스트: focused Node 17/17, Rust release config 1/1, `node scripts/build_unsigned_macos_release.mjs` -> PASS; fresh app/DMG에서 notice header와 Node `react`/Cargo `tauri` entries를 확인했다.
- 문서: task/plan/state 및 `scripts/source.md`, desktop Tauri/test source indexes 동기화 완료.
- 위험/다음: future lock or local package license-text drift는 generator failure로 release를 차단한다. next remaining RC inputs are approved icon and clean-machine GUI evidence.
