# 작업 003: local packaged app 증거와 주요 문서 동기화
Status: In Progress

## 목표와 범위
- [ ] 새 unsigned macOS packaged app을 합성 temp profile로 실행/검증하고 source/app/receipt identity 및 이번 공유 첨부 round-trip을 확인한다.
- [ ] desktop TypeScript, 영향받는 Rust/Tauri regression, release/serial p95 ≤300ms를 실행한다. MCP 전용 및 사람 GUI·다른 컴퓨터 smoke는 제외한다.
- [ ] 결과에 맞춰 `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, `MVP_RELEASE.md`만 이번 REQ-04/06/13/14 데이터 보존 계약 범위에서 동기화한다.

## 방법 선택
- TDD/검증 대상: package build/probe와 performance gates는 기존 스크립트·계약을 사용한다. 이전 phase artifact receipt를 새 결과로 재사용하지 않는다.
- 안전: release/build 출력과 receipt 목적지를 먼저 확인하고, receipt는 새 temp 경로를 사용한다. 실제 app-data/Keychain, 외부 컴퓨터 또는 사용자 문서는 변경하지 않는다.
- 종료: 동일 source fingerprint의 packaged app과 새 receipt가 package smoke를 통과하고 performance/relevant regression 결과가 기록되어야 한다. 빌드된 app/DMG identity가 불일치하면 완료 판정을 멈춘다.

## 검증
- [x] assets build, desktop TS suite, 영향 Rust/Tauri suites PASS.
- [x] release 및 직렬 성능의 데이터 크기/warmup/sample/p95 기록; ≤300ms 목표 확인.
- [ ] `build_unsigned_macos_release.mjs` fresh receipt 및 local packaged probe PASS.
- [ ] 주요 문서의 상태·경계·evidence 링크 상호 일치; 유예 기능/DOC-09/clean-machine은 완료 처리하지 않는다.
- [ ] `git diff --check`, source/index/link review 및 commit.

## 결과
- 변경: 공유 데이터 보존용 package CLI initial/restart smoke와 Node probe 단계, 통합 binary test 및 source index 추가.
- 테스트: 최신 관련 Rust/Tauri 회귀 10 targets 58/58, Node package-probe 14/14, desktop TypeScript 1,031/1,031, `packaged_data_preservation_smoke_tests` 1/1. Release/serial p95: current/history/version 0.097/0.252/0.097ms, asset metadata 0.151ms, standard diff/version diff/restore preview 0.128/0.120/0.147ms (50-doc / 1,024-line fixture, 20 samples; diff 5 warm-up); asset list p95 6.808ms, workspace list 5.336ms, detail 0.204ms (300/120 assets, 40 samples); Graph 0.406ms (120 nodes, 119 edges, 100 samples); Canvas 0.444ms (2,000 nodes, 4,000 edges, 30 samples); desktop local-10k search 15.176ms (10,000 docs + 5,000 asset metadata, 20 warm-up/200 samples); REST local-10k search/read 15.115/7.946ms (10,000 docs, 20 warm-up/200 samples). All gates within budget.
- 문서: source indexes updated; product/release status awaits fresh same-source receipt and packaged probe.
- 위험/다음: new unsigned build will replace only inspected generated `target/aarch64-apple-darwin/release/bundle/{macos,dmg}` outputs; receipt path is fresh. If build/probe fails, keep the relevant gate pending and record bounded failure evidence.
