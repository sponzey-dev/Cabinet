# 작업 006: 실제 검색 worker의 공통 authority 보호
Status: Completed

## 목표와 범위
- [x] Native document/asset projection worker의 live work reload부터 queue·Search/Graph 효과·readback까지 같은 authority를 유지한다.
- [x] busy/reserved/unknown은 no-write defer하고 독립 asset의 작업은 계속 허용한다.
- 제외: 전체 rebuild/repair·status Graph enqueue·backup(후속 task), 원본 삭제 action, 신규 API/앱 인증.

## 방법 선택
- 현재 순간: per-work admission/live reload/readback, Root→nonblocking Doc/exact asset 및 exact snapshot/parser scope 보호 완료. 최신 Native34/platform24, shared full721 terminal PASS와 scoped review 완료.
- 대상 언어·실행 단위: Rust projection worker/usecase, platform selected FTS5 composition, Native actual runtime.
- 지배적 위험: lease 취득 전에 queue state를 변경하거나 snapshot을 authority로 쓰며 예약 중 projection을 다시 노출함.
- 방법론·패턴: actual Native no-write RED → origin-bound shared guard·per-work live reload → 최소 구현·영향 검증. Whole-workspace blanket block으로 독립 asset 허용 계약을 대체하지 않는다.
- 종료 기준: 실제 root busy/reserved target/full document asset scope·stale work/restart 및 독립 asset 테스트와 영향 suite의 terminal PASS, writer entry source/index/contracts 동기화.

## 검증
- [x] RED: actual Root busy, metadata corruption, Markdown-only reserved scope 및 stale tombstone 실패를 재현.
- [x] GREEN: guard→live reload→scope validation→effects/readback; deferral은 attempts나 queue terminal state를 소비하지 않음. 최신 Native34 terminal PASS; 공유 전체 회귀는 별도 대기.
- [x] REFACTOR: Not required — per-work admission은 기존 queue state machine과 authority proof를 재사용하며 별도 대규모 정리/포맷 없음.
- [x] DOCS: source/index·major5·plan/state/context. selected index literal source paths280/missing0/duplicates0, diff check PASS.
- [x] REVIEW: selected Native workers만 guarded API 호출; legacy authority의 issuing-port/root/Doc proof와 exact snapshot/parser scope, canonical/physical refs, lease-through-queue-readback 확인. Low-level platform helpers는 caller-owned authority 전제를 명시. 전체 회귀 종료 전 task 완료 금지.

## 결과
- 변경: denied admission은 attempt/queue 변경 없이 defer; live work 재조회·identity/resumable 확인·terminal queue readback까지 lease 유지. Native document은 complete current/physical scope, asset은 exact target. Deferred response는 retryable 실패이며 독립 작업 완료 수는 보존. tombstone도 current metadata를 authority로 사용.
- 테스트: Root-busy semantic RED0/1(`/tmp/cabinet-projection-worker-root-busy-red.log`), admission missing-method RED(exit101), stale tombstone semantic RED0/1(`/tmp/cabinet-worker-stale-tombstone-red.log`). 최신 core18 PASS/failed0/ignored0/exit0(session41706, `/tmp/cabinet-worker-current-metadata-green.log`); Native11 terminal PASS는 당시 source에 한정. 이후 Native16 terminal PASS(session74480, `/tmp/cabinet-worker-native-final-current-metadata.log`). Search API/preview capability fixture 오류는 수정했으며 product RED로 계산하지 않음.
- 추가 검증: Native16 PASS/exit0(session74480, `/tmp/cabinet-worker-native-final-current-metadata.log`); 이후 corrupt metadata queue attempt 소비 RED0/1·exit101(`/tmp/cabinet-worker-corrupt-metadata-red.log`) 재현, Native admission metadata preflight 보완. 최신 GREEN Native16 PASS/failed0/ignored0/warnings0/exit0(session32143, `/tmp/cabinet-worker-native-metadata-preflight-green.log`). lease가 queue reload/transition/readback까지 유지되는 core4 추가 검증 PASS/exit0(session69780), 기존18과 중복 집계하지 않음.
- 문서: worker module/API·selected source indexes·major5/state/context 동기화. 현재 집중 검증과 전체 writer/앱 미인증 구분 유지.
- 공유 회귀: `cargo test -p cabinet-ports -p cabinet-usecases --locked --offline` -> 721 PASS/failed0/ignored0/warnings0/exit0(session75556), 186 summaries, `/tmp/cabinet-worker-full-contract-usecases.log`. 같은 실행을 재시작하지 않고 test binaries의 진행과 terminal exit를 확인했음. scoped shared-code evidence이며 전체 writer/앱 인증 아님.
- platform 영향: `cargo test -p cabinet-platform --test fts5_document_projection_runtime_tests --test fts5_search_index_tests --locked --offline` -> 24 PASS/failed0/ignored0/warnings0/exit0(session65835, `/tmp/cabinet-worker-platform-impact.log`), document runtime1/FTS5 index23. Low-level helper caller-owned authority 문서를 검토했고 doc/comment-only 변경은 동작 변경으로 집계하지 않음.
- 전체 document scope: Markdown-only asset actual RED0/1·exit101(`/tmp/cabinet-worker-markdown-scope-red.log`)에서 예약 중 queue Ready/Graph write 확인. Root→Doc 아래 exact work snapshot/parser refs로 scope 보완. canonical refs의 physical association 제거 상태와 독립 문서 허용을 검증한 최신 Native34 PASS/failed0/ignored0/warnings0/exit0(session45288, `/tmp/cabinet-worker-complete-document-scope-green.log`): attachment17/projection13/search1/repair3.
- 위험/다음: `DesktopProjectionRuntime::request_reindex/reconcile_current`와 Completed import `status()->ensure_asset_graph_reindex`는 현재 queue writer이며 common claim이 없다(직접 source 확인). 후속 enqueue 보호와 whole rebuild/repair·backup을 별도 범위로 수행한다. worker 검증은 이 entry들의 인증이 아니다. 모든 Phase2 완료 전 D1 action 비활성.
