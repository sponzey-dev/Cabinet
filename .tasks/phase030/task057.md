# 작업 057: Native current/history 조회의 release p95 인수
Status: Completed

## 목표
- [x] Phase4/A4: 실제 Native 조립과 durable synthetic store를 통한 current 문서 및 bounded history 조회가 release/serial에서 각각 p95≤300ms이고 정상 결과를 반환한다.
- 인수 기준: Markdown1024줄·문서1개·version32개·history page20개 fixture를 기존 Native mutation runtime으로 작성한다. 별도 reopen query runtime에서 current exact body/version과 history page/cursor를 검증하고, 각20warmup/200sample의 고해상도 p95를 측정한다. 잘못된 응답·표본 누락·budget 초과·비release 실행이면 인수 FAIL이다. 작은 fixture 결과를10k query 또는 package 전체 인증으로 확대하지 않는다.

## 범위
- 검증 부족 근거: platform query benchmark는 disk current/history와 in-memory search/link 조합이다. Native `DesktopDocumentQueryRuntime::execute`의 current/history는 별도 실제 조립 경계지만 기존 runtime tests에 p95 측정이 없다. Current는 current catalog 확인 뒤 exact pointer/version 조회, history는 별도 usecase/page 경로다.
- 예상 변경: `apps/desktop/src-tauri/tests/document_query_performance_tests.rs`와 Native tests source index. 기존 production runtime을 먼저 변경하지 않는다. 성능 실패가 확인되면 해당 경계의 실제 원인을 좁히고 필요한 RED/최소 수정 범위를 추가 기록한다.
- 측정 fixture·warmup/sample·300ms는 완화하지 않는다. 기존 platform20sample보다 추가 Native 측정은 더 많은 표본이며 기존 benchmark를 대체·수정하지 않는다.
- 제외: diff/restore/search/link/attachment metadata의 나머지 release 측정, 실제 app/DMG/restart 및 문서/자원 최종 인수는 후속 필수 작업이다. MCP/타 컴퓨터/실사용 profile/OS 설정/새 제품·API 제외.

## 검증
- [x] 기존 Native current/history 직접 계약과 정확한 production query 경로 대조.
- [x] 검증 테스트: actual response/readback·sample count·nearest-rank p95·release 판정. 새 제품 동작 변경이 없는 인수 측정 작업이며 인위적 RED를 만들지 않는다.
- [x] RELEASE: `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test document_query_performance_tests --test document_query_runtime_tests -- --include-ignored --test-threads=1 --nocapture`, host/fixture/build/수치·terminal/source 기록. 기존 release-only 방식으로 일반 debug gate의 성능 인증 오인을 막으며 이 명령에서는 새 인수 테스트와 sample-rank 검사, 기존 Native query 소비자를 모두 실행한다.
- [x] REVIEW: current 조회 history scan 부재의 직접 기존 계약, 결과·fixture 정리, `git diff --check`.

## 결과
- 최종 판정: session34698 actual exit0, `/tmp/cabinet-native-query-release.log`에서 새 측정/rank2PASS와 기존 Native query4PASS, 합계6PASS/0FAIL/0ignored/0filtered. `release [optimized]` 빌드, current p95=0.495ms/history p95=1.189ms≤300ms, 각20warmup/200sample·1024lines/32versions/page20. 첫 페이지20개와 다음 페이지12개/종료 cursor를 확인했다. Corrupt history index에서 current 본문 보존/history fail-closed와 exact owned fixture cleanup readback도 같은 actual 테스트에서 PASS다.
- 최종 source: 시작/종료05d7c36445350c3d320b1f5189c865162a8cc1b5999cf7b3e23d77e5d4ffe0b8/1441files 동일. 새 test와 source index만 제품 영역 변경이며 runtime/포트/저장 정책/환경 설정 변경 없음. `git diff --check` PASS, fixture namespace read-only 잔여0. 기존 Native `freshness` unused-variable warning은 관측했으나 이번 변경이 아니며 자동 수정하지 않았다. 작은 synthetic fixture 결과를 큰 catalog/package/host 안정성으로 확대하지 않는다.
- 아래 RUNNING/미확인 표현은 종료 전 관측이다. 현재 상태는 위 terminal 결과를 따른다.
- 측정 테스트를 먼저 추가했다. 200개 nearest-rank의190번째 선택/표본 개수 guard와 실제 응답 검증을 포함한다. 정상 측정 뒤 정확히 소유한 history index1개만 corrupt해 current 조회는 보존되고 history 조회는 fail-closed 하는지 대조한다. 일반 workspace에서는 release-only1개가 ignored되지만 이 task의 명시적 include-ignored release 명령으로 반드시 실행한다. Production runtime 변경은 없다.
- 선행: task055 Rust2672PASS/TS1099PASS; task056 명령 RED1FAIL→25PASS/직접62PASS/전체TS1099PASS, source48f72aff5965c0375beeecde3e023fe9f01ffa34d5f44caedb96873444df8c2f/1440files. 실제 release 성능·package 인수는 아직 없다.
- 산출물: 기존 `target/release`와 `target/aarch64-apple-darwin/release`를 확인했다. Native test는 기존 `target/release`를 재사용하고 자체 Cargo와 GUI를 중첩하지 않는다. 별도 바이너리 복사/Docker 없음; 정확히 소유한 synthetic fixture만 Drop cleanup한다.
- 실행: session34698/Cargo36476, `/tmp/cabinet-native-query-release.log`; 실제 adapter release rustc36716 진행을 확인했다. Source 시작 지문05d7c36445350c3d320b1f5189c865162a8cc1b5999cf7b3e23d77e5d4ffe0b8/1441files. Host macOS27.0.1/26A434·arm64·rustc1.94.0, 타 프로젝트 Cargo 존재는 변경/종료하지 않았다. 자체 GUI와 중첩하지 않았다. Terminal/count/p95는 아직 미확인이다.
- 경로 대조: `GetAuthoritativeDocumentRevisionUsecase`는 current pointer→`CommittedVersionRecordReader`만 사용하며 이 reader의 실제 LocalVersionStore 구현은 exact entry/snapshot을 읽는다. History는 별도 `VersionStore::list_history`다. 추가 corruption 검사는 실제 Native 조립에서 이 분리를 확인하며 코드 검토만으로 PASS를 선언하지 않는다.
- 검증: PASS — current/history Native release 성능·응답·분리·정리만 완료. 전체 A4는 미완료다.
- 다음: task058 Native 표준 문서 diff/restore preview release p95 인수. Search/link/첨부 metadata·기존 release-only 성능과 unsigned package/restart·최종 문서/자원 인수는 계속 필수다.
