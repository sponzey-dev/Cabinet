# 작업 003: local packaged app 증거와 주요 문서 동기화
Status: Completed

## 목표와 범위
- [x] 새 unsigned macOS packaged app을 합성 temp profile로 실행/검증하고 source/app/receipt identity 및 이번 공유 첨부 round-trip을 확인한다.
- [x] desktop TypeScript, 영향받는 Rust/Tauri regression, release/serial p95 ≤300ms를 실행한다. MCP 전용 및 사람 GUI·다른 컴퓨터 smoke는 제외한다.
- [x] 결과에 맞춰 `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, `MVP_RELEASE.md`만 이번 REQ-04/06/13/14 데이터 보존 계약 범위에서 동기화한다.

## 방법 선택
- TDD/검증 대상: package build/probe와 performance gates는 기존 스크립트·계약을 사용한다. 이전 phase artifact receipt를 새 결과로 재사용하지 않는다.
- 안전: release/build 출력과 receipt 목적지를 먼저 확인하고, receipt는 새 temp 경로를 사용한다. 실제 app-data/Keychain, 외부 컴퓨터 또는 사용자 문서는 변경하지 않는다.
- 종료: 동일 source fingerprint의 packaged app과 새 receipt가 package smoke를 통과하고 performance/relevant regression 결과가 기록되어야 한다. 빌드된 app/DMG identity가 불일치하면 완료 판정을 멈춘다.

## 검증
- [x] assets build, desktop TS suite, 영향 Rust/Tauri suites PASS.
- [x] release 및 직렬 성능의 데이터 크기/warmup/sample/p95 기록; ≤300ms 목표 확인.
- [x] `build_unsigned_macos_release.mjs` fresh receipt 및 local packaged probe PASS.
- [x] 주요 문서의 상태·경계·evidence 링크 상호 일치; 유예 기능/DOC-09/clean-machine은 완료 처리하지 않는다.
- [x] `git diff --check`, source/index/link review 및 commit.

## 결과
- 변경: 공유 데이터 보존용 package CLI initial/restart smoke와 Node probe 단계, 통합 binary test 및 source index 추가; 제품 behavior 변경은 불필요했다. `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, `MVP_RELEASE.md`를 부분 구현 경계와 새 증거에 맞춰 갱신했다.
- 테스트: exact source desktop TypeScript 1,031/1,031; 관련 Rust/Tauri 10 targets 58/58; package-probe TS 14/14; packaged process-restart test 1/1. macOS 27.0 arm64 unsigned RC `1.0.0-rc.1`; source fingerprint `003d9acf614a4143b8547ee715b32e7a7eafff145b938c70e8e703116c9a6f47` (1,382 inputs), app `1733b871eb23b41cf2dce88c3eb81bf5924a4f636fcaca9b997b126053be72c2`, DMG `53b8ba3e16aef8aefa45e452b1059e3af9d45536e8dcb35f893c116e79c6154a`; same-receipt `initial,restart,preservation,preservation_restart,rest` PASS. Receipt: `.tasks/task003-local-release-receipt.json`. Release/serial p95: current/history/version 0.097/0.252/0.097ms; asset metadata 0.151ms; standard diff/version diff/restore preview 0.128/0.120/0.147ms (50-doc/1,024-line, 20 samples; diff 5 warm-up); document asset list (120) 6.808ms, workspace asset list (300) 5.336ms, detail 0.204ms (40 samples); Graph 0.406ms (120 nodes/119 edges/100 samples); Canvas 0.444ms (2,000 nodes/4,000 edges/30 samples); desktop local-10k search 15.176ms (10,000 docs + 5,000 asset metadata, 20 warm-up/200 samples); loopback REST local-10k search/read 15.115/7.946ms (10,000 docs, 20 warm-up/200 samples). All applicable budgets passed.
- 문서: 주요 문서 5종, source index, 상태·컨텍스트와 계획/task 기록을 동기화했다. 결합 흐름과 package receipt는 이번 데이터 보존 목표만 입증한다. 일반 생성 bundle을 로컬 앱 프로세스가 사용 중이어서 별도 임시 worktree에서 package를 빌드·검사했다.
- 위험/다음: 이 계획 범위에는 남은 작업이 없다. MCP 제외 workspace aggregate, 실제 Keychain 계정, clean-machine 설치, 사람 GUI, 타 플랫폼과 DOC-09는 미검증·유예·미결정으로 남기며, 범위 확장은 새 계획에서 다룬다.
