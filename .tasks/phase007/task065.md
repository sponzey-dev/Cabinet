# 작업 065: current-source macOS package와 실제 UX gate
Status: Completed

## 목표와 범위
- [x] current source로 macOS release `.app`을 다시 빌드하고 source/app SHA-256을 결합한다.
- [x] 실제 packaged WebView에서 1k/5k/10k scale evidence를 다시 생성한다.
- [x] 실제 앱에서 Phase 9 사용자 상호작용과 재시작 복원을 검증한다.
- 제외: 실패가 발견되지 않은 기능의 재설계와 유예 플랫폼 검증.

## 기능 단위
- [x] 단위 1: production asset과 Tauri release bundle을 current source에서 생성한다.
- [x] 단위 2: package identity가 일치하는 scale report의 profile 3, finding 0을 확인한다.
- [x] 단위 3: Home/Global/Local graph의 hover, click, drag, 메뉴, 설정, resize, route, restart를 실제 UI에서 검증한다.

## 아키텍처·설정·로그·상태
- [x] packaged smoke는 presentation/native adapter만 검증하고 domain/usecase 계약을 우회하지 않는다.
- [x] 외부 환경은 프로세스 시작 인자로 한 번만 전달하고 런타임 재설정을 추가하지 않는다.
- [x] evidence에는 지문, 안정 stage, count와 timing만 기록하고 사용자 문서·경로·파일명을 기록하지 않는다.
- [x] graph lifecycle은 mount/active/disposed와 preference restore 상태를 packaged smoke와 scale collector에서 확인한다.

## TDD와 검증
- [x] stale package를 current evidence로 인정하지 않는 fingerprint gate를 확인한다.
- [x] `node scripts/build_desktop_assets.mjs`를 통과시킨다.
- [x] `../../node_modules/.bin/tauri build`를 통과시킨다.
- [x] packaged scale smoke가 profile 3, finding 0으로 통과한다.
- [x] Home 요약 graph의 hover/focus/click/전체 화면을 확인한다.
- [x] Global graph의 zoom/pan/keyboard, node hover/click, drag pin을 확인한다.
- [x] context menu가 viewport 안에 열리고 실제 action을 수행하는지 확인한다.
- [x] Filters/Groups/Display/Forces와 기본값 복원이 즉시 안정적으로 반영되는지 확인한다.
- [x] Local graph의 depth 변경과 center action을 확인한다.
- [x] resize와 route 왕복에서 freeze, blank, layout jump가 없는지 확인한다.
- [x] packaged restart smoke에서 첨부와 Canvas durable readback을 확인한다.
- [x] 재시작 후 global/local preference가 실제 사용자 조작 결과와 일치하는지 수동 확인한다.

## 완료 보고
- [x] source/app fingerprint와 package 경로를 기록한다.
- [x] 실행 명령, scale 결과와 자동 UX 결과를 기록한다.
- [x] 실패 항목은 재현 조건과 다음 TDD 작업으로 분리한다.
- [x] 모두 통과하면 최종 기준 문서 동기화 작업을 생성한다.

## 실행 결과

- source fingerprint: `50773918e276b122876e988a26f8cca0325bc7869f3189df30997cb428d69150`
- app fingerprint: `0e9e90ea00a45559a7a2bcb73203688ff6605bd66c612b38081ea098001b02f0`
- package: `target/release/bundle/macos/Sponzey Cabinet.app`
- package artifact: 3개, 총 8,105,495 bytes
- packaged UI smoke: 200 samples, p95 41ms, error 0, action 124, durable readback 58
- packaged visual evidence: route viewport 30, renderer viewport 10, artifact 40, screenshot 30
- packaged accessibility: 6개 route의 route/focus/keyboard 검증, named control 203/203, error 0
- packaged restart: attachment와 Canvas text durable readback 통과
- packaged scale: 1k/5k/10k profile 3, finding 0, source/app fingerprint 일치
- desktop TypeScript regression: 925/925 통과
- Rust desktop shell: 격리된 `CARGO_TARGET_DIR`에서 전체 통과
- Rust workspace excluding desktop shell: 격리된 `CARGO_TARGET_DIR`에서 전체 통과

## 실제 앱 승인 결과

- Accessibility API와 macOS CGEvent를 사용해 release `.app`의 실제 WebView 입력을 검증했다.
- hover, wheel zoom, background pan, keyboard zoom/pan, single-click open과 drag pin이 통과했다.
- 우클릭 메뉴는 Cabinet의 `선택`과 `열기`만 표시하고 WebView 기본 `Reload`를 노출하지 않는다.
- Global/Local 설정, local depth/center, resize/route 왕복에서 blank, freeze와 position jump가 없었다.
- 재시작 뒤 `첨부 포함`과 Global/Local 독립 camera/filter preference가 복원됐다.
- 초기 Computer Use native pipe 실패는 검증 수단을 macOS Accessibility/CGEvent로 전환해 해소했으며 제품 차단 요인이 아니다.
