# 작업 058: Native 표준 문서 diff/restore preview release p95 인수
Status: Completed

## 목표
- [x] Phase4/A4: Native current↔version·version↔version diff와 restore preview가 표준 Markdown fixture에서 정확한 결과를 반환하고 각각 release/serial p95≤300ms다.
- 인수 기준: 문서1개/1024줄/서로 다른2개 durable version을 기존 mutation runtime으로 작성한다. 별도 Native diff와 authoring preview runtime의 기본 정책을 사용하며 첫 줄 제목/한 줄 본문 변경만 결과에 반영해야 한다. 각20warmup/200sample·고해상도 nearest-rank p95, exact version/preview expected current와 can_restore, no-write readback 및 terminal/source/fixture cleanup을 기록한다. Admission 시간만 측정하거나 가짜 committed reader·응답 오류·부족한 표본·budget 초과는 FAIL이다.

## 범위
- 부족 근거: platform standard diff benchmark는 fixed pointer/in-memory reader의 computation이고 Native background-start 단일300ms는 결과 완료 p95가 아니다. 실제 Native 기본 diff/restore preview 경계를 측정해야 한다.
- 기존 확장점: `DesktopDocumentDiffRuntime::execute`의 CurrentToVersion/Versions와 `DesktopDocumentAuthoringRuntime::execute(PreviewRestore)` 조립. 예상 변경은 Native `document_diff_performance_tests.rs`와 tests source index다. Production runtime/정책은 실제 실패가 확인되기 전 변경하지 않는다.
- 동일 비교 usecase의 두 입력 모드와 restore preview 두 행동만 인수한다. 첨부가 없는 표준 문서 fixture이며 populated-asset metadata/availability의 다른 조회 성능을 대체하지 않는다.
- 제외: actual restore command mutation은 task049 등의 기능 근거를 승계한다. Search/link/첨부 metadata·기존 release-only 성능·unsigned package/restart·문서/자원은 후속 필수다. MCP/타 컴퓨터/실사용 profile/OS 설정/서명·새 제품/API 제외.

## 검증
- [x] 실제 기본 정책·DTO/응답과 기존 Native diff/authoring 직접 소비자 확인.
- [x] 인수 측정 테스트·결과 정확성·preview no-write/expected version·sample-rank 검증. 제품 동작 변경 없는 측정 작업이며 인위적 RED 없음; 실패 시 해당 실제 경계만 보완한다.
- [x] `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test document_diff_performance_tests --test document_diff_runtime_tests --test document_authoring_runtime_tests -- --include-ignored --test-threads=1 --nocapture` actual terminal/수치/host/source.
- [x] REVIEW: 기본 production policy·source 동일성·민감 원문 없는 측정 로그·exact owned fixture cleanup·`git diff --check`.

## 결과
- 선행: task055 최신 기능 Rust2672/TS1099PASS, task056 명령 계약25/62/전체TS1099PASS; task057 Native current/history release6PASS/0ignored·p950.495/1.189ms, source05d7c36445350c3d320b1f5189c865162a8cc1b5999cf7b3e23d77e5d4ffe0b8/1441files. 이 수치는 이번 diff/preview 성능 근거가 아니다.
- 자원: 기존 target/release와 격리 소유 fixture 재사용 정책, 자체 Cargo/GUI 중첩 금지·serial. 별도 바이너리 복사/Docker 없음. 이전 package 검증용 profiles는 A4 뒤 정리 예외로 유지한다.
- 변경: 측정 tests와 Native tests source index만 추가했다. 기본 sync policy2MiB/100000lines/10000hunks와 context3 유지, 실제 Native runtime/저장·복원 정책 변경 없음. 200개 nearest-rank 검증과 complete response/2hunks/added2·removed2/제목·exact versions, restore expected current/can_restore·첨부Known-empty를 검증했다.
- 검증: session13177 actual exit0, `/tmp/cabinet-native-diff-preview-release.log`에서 authoring41/측정·rank2/diff8=51PASS/0FAIL/0ignored/0filtered. Current↔version p950.347ms, version↔version0.303ms, restore preview0.486ms≤300. 각20warmup200samples/1024lines/문서1개/version2, macOS27.0.1/26A434 arm64/rustc1.94.0 release optimized/serial. 현재본문·version/이력2개 readback과 저장소 전체 directory/file/bytes 무변경 assertion PASS.
- Source/정리: 시작/종료526189fe1ce3eb08f590161db2770eb3b44cacc3a000074f12851aea678665b2/1442files 동일. `git diff --check` PASS, 측정 로그는 고정 target/조건/수치만 기록한다. Exact owned fixture cleanup PASS와 namespace read-only 잔여0. 기존 target/release 재사용, 새 binary copies/Docker/GUI 없음. Untouched Native unused-variable warning은 별도 관측으로 유지한다.
- 다음: task059 기존 Native selected FTS10k 검색 및 durable commit-to-search freshness release gate. 링크/첨부 metadata·나머지 성능·최신 unsigned package/restart·문서/자원 인수는 계속 필수이며 이번 작은 no-asset fixture PASS로 대체하지 않는다.
