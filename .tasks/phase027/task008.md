# 작업 008: selected Search SQLite 시작·교체 쓰기 보호
Status: Completed

## 목표와 범위
- [x] 공용 selected SQLite 열기의 생성/schema/backfill을 같은 app-store·deletion journal authority 아래 수행한다. Projection/DocumentSearch/AssetSearch 생성자 모두 적용하며 busy/reserved/corrupt에서 변경 없이 실패·유예한다.
- [x] 손상 selected index의 backup rename을 같은 authority 아래 수행하고, 성공·실패 뒤 원본/backup 상태를 검증한다.
- 제외: generation 활성화·전체 rebuild/repair 실행, import status enqueue, backup package, D1 삭제 UI, 신규 API·플랫폼·실제 앱 인증.

## 방법 선택
- 현재 순간: cold3/rename、warm backfill/journal 및 sidecar 손실 actual RED를 해소했다. 세 생성자는 읽기 전용 warm handle을 유지하고 필요한 schema/backfill만 complete store/journal authority 아래 수행한다. Private writer는 기존 guarded worker 안에서만 initialized RW handle을 열고 닫는다. Latest Native125/platform36 terminal PASS; whole maintenance/app 인증은 아니다.
- 대상 언어·실행 단위: Rust Native composition과 cabinet-platform SQLite adapter, actual synthetic app-root integration tests.
- 지배적 위험: warm 파일 존재를 read-only로 오인한 hidden schema/backfill writes, pending 삭제 중 index 생성/교체, Root/gate 중첩 획득과 foreign path admission.
- 선택한 방법론·패턴: 현재 호출·warm 경계 확인 → actual busy/reservation no-write RED → same-origin whole-store/journal proof를 효과·readback까지 유지. warm 읽기 전용 경로를 쓸 경우 실제로 writes가 없음을 검증하며, mutation 가능성을 숨겨 availability 성공으로 바꾸지 않는다.
- 검증 근거·종료 기준: 세 생성자 cold/warm·busy/reserved·redirect·missing/corrupt index와 rename/retry/restart 영향 테스트; 집중 platform/Native 및 변경 공유 계약 회귀 terminal PASS, source/index·주요 문서와 상태 동기화.

## 검증
- [x] RED: 공통 store claim 중 세 생성자가 SQLite를 만들고 corrupt recovery가 원본을 교체하는 actual RED4 확인. active 예약·warm backfill/redirect는 추가 검증에 남김.
- [x] GREEN: retained store/journal authority, active/busy 무변경, warm key readiness·보호된 backfill/retry, no-create/no-DDL scoped writer 및 inode/absence rename readback.
- [x] REFACTOR: initialized connection 상태 조립만 추출하고 private writer boundary를 분리; 새 module만 format, Native lib 일괄 포맷 없음.
- [x] DOCS: selected source/module/API/index와 major5·plan/state/context scoped 상태 동기화.
- [x] REVIEW: private writer 호출은 execute_guarded의 Root/Doc lease 안에만 있음; whole-store 초기화는 nested workspace claim 없음. SQLite recovery evidence는 초기화/rename 전에 차단, current/asset projection 영향 회귀 PASS. 신규 production dependency·환경·로그·UI 없음.

## 결과
- 변경: 세 생성자의 read-only warm/bootstrap 분리와 key readiness, 전체 store/journal 아래 생성/schema/backfill/readback, private scoped writer의 no-create/no-DDL open, recovery sidecar 무변경 거부 및 guarded corrupt rename/원본 absence·backup inode 검증. Synthetic SQLite key fault를 직접 검증하려 기존 rusqlite를 dev-dependency로만 연결했다. Graph asset fixture에 실제 checksum 원본, revision-migration fixture에 사전 초기화 SQLite, Global Graph fixture에 exact live/version source를 보완했고 production admission은 약화하지 않았다.
- 테스트: Native `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test projection_runtime_tests selected_sqlite_ --locked --offline` session77307 terminal exit101, 0 PASS/4 FAIL/ignored0/filtered19/warnings0(`/tmp/cabinet-selected-sqlite-store-busy-red.log`). Cold3는 busy 중 파일 생성, corrupt1은 원본 bytes 변경 assertion으로 실패; compile 오류 아님.
- 추가 검증: 기존 writable warm open이 missing key를 보완해 파일 bytes를 바꾸는 actual RED1/exit101/session34352(`/tmp/cabinet-selected-sqlite-warm-read-red.log`). New reader 적용 후 `cargo test -p cabinet-platform --test fts5_search_index_tests --locked --offline` terminal26 PASS/0 FAIL/0 ignored/warnings0/exit0/session64913(`/tmp/cabinet-selected-sqlite-read-only-green.log`).
- 추가 RED: busy warm open이 journal을 제거하는 actual1/exit101/session10020(`/tmp/cabinet-selected-sqlite-projection-warm-red.log`), corrupt+WAL 보존 actual1/exit101/session13904(`/tmp/cabinet-selected-sqlite-sidecar-red.log`). 초기화가 rename 전에 WAL을 처리하는 경로도 차단했다. 임시 fixture mutable binding compile 오류는 실제 RED로 계산하지 않음.
- Native 검증: 첫 boundary 변경 projection23 PASS/exit0/session38661(`/tmp/cabinet-selected-sqlite-boundary-green.log`). root admission·warm query 무변경/redirect fixture 추가 후 `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test projection_runtime_tests --test document_search_runtime_tests --locked --offline` 2 suites26 PASS/0 FAIL/0 ignored/warnings0/exit0/session45594(`/tmp/cabinet-selected-sqlite-query-boundary-green.log`). 이는 existing-file Projection 보호 완료가 아니다.
- 최종 Native: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test projection_runtime_tests --test document_assets_runtime_tests --test document_search_runtime_tests --test projection_repair_operation_runtime_tests --test asset_import_operation_runtime_tests --test document_authoring_runtime_tests --test v2_knowledge_search_runtime_tests --test global_graph_runtime_tests --locked --offline` session42263 terminal exit0, 8 suites125 PASS/failed0/ignored1/warnings0(`/tmp/cabinet-selected-sqlite-native-final.log`). `selected_fts5_desktop_v2_runtime_meets_local_10k_p95`는 release-only 성능 gate로 Phase4에 남으며 helper ignored가 아니다. 중간 실패/초기 proof를 supersede함.
- 최종 platform: `cargo test -p cabinet-platform --lib --test fts5_search_index_tests --test fts5_asset_projection_presence_tests --locked --offline` session24439 terminal exit0, 3 suites36 PASS/failed0/ignored0/warnings0(`/tmp/cabinet-selected-sqlite-platform-final.log`).
- 문서: selected platform/Native source index와 API 계약 동기화. SQLite WAL read-only도 sidecar를 만들 수 있는 공식 계약(https://sqlite.org/wal.html#read_only_databases)에 따라 warm nonmutating 경로는 WAL/recovery evidence를 거부한다. plan/major5는 scoped 진척·남은 경계를 명시한다.
- 위험/다음: 이후 generation/global catalog/rebuild/repair는 outer proof를 검증해 borrow해야 한다. task008 완료만으로 전체 maintenance·writer·앱 인증을 주장하지 않는다. Phase2 완료 전 삭제 action 비활성 유지.
