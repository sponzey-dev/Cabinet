# 작업 061: Native 첨부 목록·shared metadata detail release p95 인수
Status: Completed

## 목표
- [x] Phase4/A4: 실제 durable current association/catalog를 사용하는 문서 첨부 목록과 공유 asset metadata detail이 정확한 결과를 반환하고 각각 release/serial p95≤300ms다.
- 인수 기준: Native canonical 문서2개와 서로 다른 원본/metadata20개를 소유 synthetic store에 작성하고 기존 Native link로 primary 문서20개/secondary 문서의 shared asset1개를 연결한다. 기존 `DesktopDocumentAssetsRuntime::execute(list_document_assets)`와 `detail`의20개 목록·metadata/label/size/status 및 shared reference2·현재 문서 제목을 검증한다. 각20warmup200sample·nearest-rank·actual current/history/original readback·source/host/terminal·cleanup 필수다. Empty/누락/잘못된 참조/응답·불충분 표본·budget 초과는 FAIL이다.

## 범위
- 부족 근거: platform metadata query benchmark는 Native mapper/조립 전체를 인증하지 않는다. 실제 Native document association/catalog 조회와 shared detail의 current title lookup 경계를 측정한다.
- 기존 확장점: Native assets runtime list/detail/link, current document mutation/query, 실제 metadata/object storage fixture ports. 예상 변경은 Native `document_asset_metadata_performance_tests.rs`와 tests source index다. Production runtime/정책 변경은 실제 실패가 확인되기 전 하지 않는다.
- Fixture 정합성: 기존 assets tests의 raw legacy Unknown association fixture를 새 canonical Known-empty 문서로 오인하지 않는다. 문서는 Native Create로 작성하고 Native link로 current snapshot과 association을 연결한다. Metadata/원본 재고 seed와 링크 생성은 측정 밖의 준비 단계이며 실제 import/preview 성능을 인증하지 않는다.
- 제외: preview bytes/원본 삭제 command 성능·새 형식/새 API/MCP/타 컴퓨터/실사용 profile/OS 설정/서명. 기존 REST/Graph/Canvas/Capture release 성능·최신 package/restart·최종 문서/자원 인수는 후속 필수다.

## 검증
- [x] 실제 DTO/catalog/current association·원본 fixture port와 Native link/current guard 확인.
- [x] 검증 테스트: populated20개·shared2참조/제목·정확한 metadata와 current/history/original 전후 보존·200개 rank/cleanup. 제품 동작 변경 없는 측정 작업이며 인위적 RED 없음.
- [x] `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test document_asset_metadata_performance_tests --test document_assets_runtime_tests -- --include-ignored --test-threads=1 --nocapture` actual terminal/p95/host/source.
- [x] REVIEW: 직접 경계·canonical Known/current 일치·no raw content/path/ID 측정 로그·fixture 정리·`git diff --check`.

## 결과
- 선행: task060 Native related3PASS/0ignored, p951.358ms≤300, sourceaf498532e6cb8ed9d8eca91013f7c8b35867dd0bca81dad5c3c91716d886e91a/1443files. Task055~059 scoped 결과는 각 task가 소유하며 이번 metadata 성능 증거가 아니다.
- 자원: 기존 target/release·Cargo locked/offline -j1·tests serial·자체 GUI 중첩 금지. 소유 synthetic fixture만 cleanup한다. 별도 binary copies/Docker 없음; 이전 package profile 예외는 A4 뒤 정리한다.
- 변경: 새 measurement test와 source index만 추가했다. Native canonical Create2개, workspace authority 안의 private staging/content-addressed publisher와 durable metadata catalog로20개 재고를 준비했다. Native link와 단계별 projection 완료로 primary20개/secondary shared1개를 연결했으며 raw legacy Unknown fixtures는 사용하지 않았다. 생산 runtime/정책 변경 없음.
- 검증: session17927 actual exit0, `/tmp/cabinet-native-metadata-release.log`에서 새 측정/rank2+기존 assets17=19PASS/0FAIL/0ignored/0filtered. Document list p951.721ms/shared detail0.285ms≤300, 각각20warmup200samples·문서2개/원본20개/공유 current 참조2. 정확한 목록·metadata/label/size/status/현재 문서 제목·21/2개 이력과 본문/version 전후 보존, 모든 original bounded/hash-verified bytes 동일성 PASS.
- Source/정리: 시작/종료a2da9d638d50c51735b49ec7d8f083f2a6c06ccb65f41ba56490777692bda693/1444files 동일. Host macOS27.0.1/26A434 arm64/rustc1.94.0 release/serial·자체 GUI 없음. `git diff --check` PASS, exact owned fixture cleanup PASS와 namespace 잔여0. 기존 target/release 재사용·별도 binary copies/Docker 없음. 재고 준비는 actual import/preview/package 성능 인증이 아니다.
- 다음: task062 기존 Native Graph/Canvas query release 성능 gate. Capture/기존 REST·최신 unsigned package/restart·최종 문서/자원 인수는 계속 필수이며 전체 A4는 미완료다.
