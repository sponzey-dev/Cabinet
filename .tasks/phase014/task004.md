# 작업 004: 복원 이후 파생 문서 제목 readback
Status: Completed

## 목표와 범위
- [x] 결합 shared-asset fixture에서 workspace backup/restore와 runtime 재시작 뒤 두 연결 문서의 asset-detail title이 각각 canonical current Markdown 첫 줄의 파생 제목과 일치함을 assertion한다.
- [x] packaged preservation restart smoke에서도 같은 title readback을 검증하고 새 current-source receipt/probe를 만든다.
- 제외: UI/layout 변경, 제목 저장 형식 변경, 다른 제품 요구의 구현.

## 방법 선택
- 현재 순간: task002/test003은 current body·history·asset bytes·metadata/association·Graph/Canvas를 읽지만 asset detail의 `linked_documents[].title`은 결합 흐름에서 직접 확인하지 않는다.
- 대상 언어·실행 단위: Rust Tauri integration test와 packaged binary CLI process-restart smoke; `apps/desktop/src-tauri`.
- 지배적 위험: body/history/association은 맞아도 asset detail이 stale 또는 다른 version의 title을 표시하는 경우를 놓치는 것.
- 선택한 방법론·패턴: characterization/TDD assertion-first. 기존 title reader 계약이 통과하면 동작 코드는 바꾸지 않고 regression oracle만 보강한다.
- 검증 근거·종료 기준: 결합 E2E와 packaged two-process test의 두 title assertion, focused Rust/Tauri regressions, 새 source/app/DMG receipt와 동일-source 5-stage probe PASS.

## 검증
- [x] RED 또는 BASELINE: 두 fixture에 title assertion을 먼저 추가. 기존 runtime에서 결함은 재현되지 않고 characterization 결과가 통과.
- [x] GREEN: `shared_attachment_restore_backup_roundtrip_e2e` 1/1, `packaged_data_preservation_smoke_tests` 1/1, 관련 Rust/Tauri 10 targets 58/58 통과; runtime behavior 변경 불필요.
- [x] REFACTOR: Not required: test assertion 외에 동작/구조 변경이 없어 정리할 대상 없음.
- [x] DOCS: fresh receipt와 package identity를 `MVP_RELEASE.md` 및 실행 상태 문서에 동기화.
- [x] REVIEW: current body→derived title authority, two-document association ordering, safe synthetic profile, no normal app-data/Keychain access 검토.

## 결과
- 변경: 결합 E2E와 packaged CLI restart readback에 current-derived linked-document title assertion 추가; behavior 변경 없이 `source.md` 인덱스 2곳 동기화.
- 테스트: desktop TypeScript 1,031/1,031, package-probe TypeScript 14/14, title targets 2/2, 관련 Rust/Tauri 10 targets 58/58 PASS. release/serial p95: 50-doc current/history/version 0.053/0.137/0.047ms (20 samples, 0 warm-up); 1,024-line diff/version diff/restore preview 0.136/0.152/0.189ms (5 warm-up/20 samples); 120-document-asset list 7.448ms, 300-workspace-asset list 5.817ms, detail 0.215ms (40 samples); Graph 120 nodes/119 edges 0.454ms (100 samples); Canvas 2,000 nodes/4,000 edges 0.424ms (30 samples); desktop local-10k 15.341ms (20 warm-up/200 samples); loopback REST local-10k search/read 21.258/7.006ms (10,000 docs, 20 warm-up/200 samples). All observed budgets pass.
- 패키지: macOS 27.0 arm64 unsigned RC `1.0.0-rc.1`, 1,382 source inputs. Fresh source `794ab1a99d508a980f7a193ba89ef7eda673c034a74f99740c185ff5a33e5c5e`, app `985a303e71fa26a61ef7520d2f72e25b855bd8a263b7096f4af13dcb8cb40182`, DMG `ac1328c4d7eab215696aaed31b4e1e2c2f58c0e5714cc4e93a2e9048c03ab707`; 동일 receipt의 `initial,restart,preservation,preservation_restart,rest` 모두 PASS. 경로 비포함 receipt: `.tasks/task004-local-release-receipt.json`.
- 문서: `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, `MVP_RELEASE.md`, source index, 계획·작업·상태 기록을 현재 evidence와 일치시켰다.
- 위험/다음: 계획의 좁은 데이터 보존 DoD는 충족했다. 이 결과는 제품 전체, MCP 제외 workspace aggregate, 실사용자 Keychain, clean-machine 설치/사람 GUI, signed/public release 또는 DOC-09 승인을 뜻하지 않는다. 실제 실행 중인 로컬 앱 bundle은 변경하지 않았다.
