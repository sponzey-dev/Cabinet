# 작업 059: Native selected search와 durable 검색 freshness release 인수
Status: Completed

## 목표
- [x] Phase4/A4: 기존 selected FTS5 desktop v2 검색의10k indexed documents/5k asset metadata fixture가 p95≤150ms이고, durable authoring commit→projection publication→정확한 최신 검색 결과가 p95≤1s다.
- 인수 기준: 기존 각20warmup/200sample·release/serial·150ms/1s를 유지한다. FTS page는 요청 limit20개·valid public resource/source revision·continuation을 실제 검증해야 하며 `ok`지만 빈 page인 경우 FAIL이다. Freshness는 기존 exact latest-token/문서1개 반환 검사를 유지한다. 두 기능의 실제 terminal/count/source/host/fixture cleanup을 확인한다. Freshness1s는 검색 단독150ms/일반 조회300ms 기준을 대체하지 않는다.

## 범위
- 기존 확장점: `v2_knowledge_search_runtime_tests::selected_fts5_desktop_v2_runtime_meets_local_10k_p95`와 `search_freshness_performance_tests::durable_document_commit_to_search_freshness_stays_within_one_second_p95`, 직접 Native search 소비자.
- 먼저 발견한 검증 부족: FTS benchmark의 warmup/측정은 현재 `response.ok`만 확인한다. 실제20개 결과·cursor/revision 검증을 같은 benchmark에 추가해 false-empty 성공을 인수로 인정하지 않는다. Production runtime/정책 변경은 실제 실패 전 수행하지 않는다. 예상 편집은 해당 test와 source index, 상태 문서뿐이다.
- Fixture 구분:10k/5k는 실제 selected projection에 seed된 indexed records이며10k canonical 본문/원본 모두가 존재하는 workspace나 패키지 인증이 아니다. 기존 다른 실제 authoring→검색 resource read/related tests로 current source 연결을 별도 검증한다.
- 제외: MCP/새 서비스·API/타 컴퓨터/실사용 profile/OS 설정/서명. 링크/첨부 metadata·기존 REST/Graph/Canvas/Capture release 성능·최신 package/restart·문서/자원 인수는 후속 필수다.

## 검증
- [x] 실제 page/fixture contract와 기존 current-resource read/related source 확인.
- [x] 기존 측정 fixture/budget/sample은 유지하고 응답 정확성 guard만 보강한다. 테스트 검증 강화 작업이며 인위적 제품 RED 없음; 실제 실패는 보존하고 해당 경계만 수정한다.
- [x] `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test v2_knowledge_search_runtime_tests --test search_freshness_performance_tests --test document_search_runtime_tests -- --include-ignored --test-threads=1 --nocapture` 실제 terminal/p95/host/source.
- [x] REVIEW: source 일치·직접 범위·기존 Root/durability·150ms/1s 유지·fixture 정리·`git diff --check`.

## 결과
- 최종 판정: session46387 actual exit0, `/tmp/cabinet-native-search-freshness-release.log`에서 Native search1/freshness1/v2 search4=6PASS/0FAIL/0ignored/0filtered. 보강된10k/5k indexed search p9514.508ms≤150, durable commit→projection→정확한 latest-token 검색 p95299.942ms≤1000. 각20warmup200samples, release/serial·같은 Mac 조건이다. V2 public page guard의 잘못된10개 경우와 실제 current resource read/related도 PASS다.
- Source/정리: 시작/종료7c62ca452c668698aaf7f2408dd3dfab45357813833e0c46ca497717d797492e/1442files 동일. Tests/index만 변경, 생산 runtime·query policy·durability는 변경하지 않았다. `git diff --check` PASS, v2-search/freshness namespace read-only fixture 잔여 각각0. 기존 target/release 재사용, 자체 GUI/별도 binary copies/Docker 없음. 결과는 indexed fixture와 한 문서 freshness 범위이며10k canonical workspace/package/host 안정성 인증이 아니다.
- 아래 실행 중 표현은 종료 전 관측이다. 현재 판정은 위 terminal 결과를 따른다.
- 선행: task058 Native diff/preview51PASS/0ignored, p950.347/0.303/0.486ms, source526189fe1ce3eb08f590161db2770eb3b44cacc3a000074f12851aea678665b2/1442files. Task057 current/history·task055/056 기능/빌드 계약 완료는 각 task source의 근거다.
- 자원: 기존 target/release 재사용, 자체 Cargo/GUI 중첩 금지·serial; 소유 synthetic fixtures만 사용/cleanup, 별도 바이너리 복사/Docker 없음. 기존 package profiles의 보존 예외는 A4 뒤 정리한다.
- 실행: session46387/Cargo73947, `/tmp/cabinet-native-search-freshness-release.log`; source 시작7c62ca452c668698aaf7f2408dd3dfab45357813833e0c46ca497717d797492e/1442files. 이전과 같은 macOS27.0.1/26A434 arm64/rustc1.94.0 release/serial, 자체 GUI 없음. Terminal/수치는 미확인이다.
- 보강: benchmark는 측정 시간 안에서20개 서로 다른 public resource·title/citation/source/revision·continuation을 확인한다. Pure guard test는 failed/missing/empty/short/duplicate/cursor/revision/resource/source/item-revision의 잘못된 page를 거부한다. 기존 fixture·20warmup200samples·150ms를 유지했고 production runtime은 수정하지 않았다.
- 검증: PASS — selected search와 durable freshness release gate만 완료. 전체 A4는 미완료다.
- 다음: task060 실제 Native outgoing/incoming link 조회의 release p95 인수. 첨부 metadata·나머지 기존 release 성능·최신 unsigned package/restart·문서/자원 인수는 계속 필수다.
