# 작업 060: Native outgoing/incoming link 조회 release p95 인수
Status: Completed

## 목표
- [x] Phase4/A4: 실제 durable current 문서/링크 projection을 사용하는 기존 Native related 조회가 outgoing/incoming 결과를 정확히 반환하고 release/serial p95≤300ms다.
- 인수 기준: current 문서21개(center1/outgoing target10/incoming source10), 서로 구분되는20개 current relation을 기존 authoring/projection runtime으로 작성한다. Center의 public resource를 기존 selected search로 얻고 Native `DesktopV2KnowledgeAccessRuntime::list_related`에서20개 관계·방향·대상·source revision을 검증한다. 20warmup/200sample, actual readback·source/host/terminal 및 exact owned fixture cleanup을 기록한다. 빈/중복/방향 오류·누락된 metadata·불충분 표본·budget 초과는 FAIL이다.

## 범위
- 부족 근거: platform query benchmark의 link index는 in-memory다. 기존 Native v2 current-search-resource test는 실제 관련 결과1개 기능을 검증하지만 release p95를 측정하지 않는다. 같은 Native access 조립과 `PersonalLocalKnowledgePorts`의 durable relation/current authority를 사용한다.
- 예상 변경: Native `document_link_performance_tests.rs`와 tests source index. 실제 Native query/relation policy는 실패가 확인되기 전 변경하지 않는다. 새 API/MCP를 추가하지 않으며 이미 존재하는 related read/query 계약만 측정한다.
- 결과 범위: 작은21문서/20관계 fixture의 Native link query 인수다. 전체 Graph renderer/큰 topology/UI IPC나10k relation 성능을 인증하지 않는다. Graph/Canvas의 기존 별도 release gate는 남아 있다.
- 제외: 첨부 metadata·기존 REST/Graph/Canvas/Capture release 성능·최신 unsigned package/restart·최종 문서/자원 인수는 후속 필수다. MCP/타 컴퓨터/실사용 profile/OS 설정/서명·새 제품/서비스 제외.

## 검증
- [x] 기존 durable related query/DTO와 current projection seed·parser 계약 확인.
- [x] 검증 테스트: 정확한20개 결과와 incoming/outgoing10개씩, public resource/revision·200개 nearest-rank·read-only current/history 유지. 제품 동작 변경 없는 측정 작업이며 인위적 RED 없음.
- [x] `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test document_link_performance_tests --test v2_knowledge_access_runtime_tests -- --include-ignored --test-threads=1 --nocapture` 실제 수치·terminal/source/host.
- [x] REVIEW: 직접 경계·current authority·no raw body/path/ID 측정 로그·fixture 정리·`git diff --check`.

## 결과
- 선행: task059 search/freshness6PASS/0ignored, p9514.508ms≤150/299.942ms≤1000, source7c62ca452c668698aaf7f2408dd3dfab45357813833e0c46ca497717d797492e/1442files. 다른 task의 scope/수치는 각 task가 소유하며 이번 link 성능 증거가 아니다.
- 자원: 기존 target/release 재사용·Cargo locked/offline -j1·tests serial·자체 GUI 중첩 금지. 소유 synthetic fixture만 cleanup한다. 별도 binary copies/Docker 없음; 이전 package profiles 보존 예외는 A4 뒤 정리한다.
- 변경: 새 Native measurement/rank test와 source index만 추가했다. Native authoring21개→projection 실제 publication→selected search public resource→기존 related query 경계로21문서/20관계를 검증한다. Adapter는 durable link index와 current document catalog, selected FTS resource resolution을 사용하며 생산 runtime/정책은 변경하지 않았다.
- 검증: session43527 actual exit0, `/tmp/cabinet-native-link-release.log`에서 새 측정/rank2+기존 Native v2 access1=3PASS/0FAIL/0ignored/0filtered. Native related p951.358ms≤300, outgoing/incoming 각10개의 정확한 target/title/direction·resource 중복0·source revision을20warmup200sample에 확인했다. 전체21문서의 current 본문/version/revision1·history1개를 전후 readback으로 비교해 무변경 PASS.
- Source/정리: 시작/종료af498532e6cb8ed9d8eca91013f7c8b35867dd0bca81dad5c3c91716d886e91a/1443files 동일. Host macOS27.0.1/26A434 arm64/rustc1.94.0 release/serial·자체 GUI 없음. `git diff --check` PASS, exact owned fixture cleanup PASS와 namespace 잔여0. 기존 target/release 재사용·별도 binary copies/Docker 없음. 작은 fixture의 Native related query 인증이며 UI IPC/대형Graph/package를 인증하지 않는다.
- 다음: task061 Native 문서 첨부 목록과 shared asset metadata detail release p95 인수. 나머지 기존 release 성능·최신 unsigned package/restart·문서/자원 인수는 계속 필수이며 전체 A4는 미완료다.
