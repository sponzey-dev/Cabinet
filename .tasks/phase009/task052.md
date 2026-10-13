# 작업 052: P1 local durable search-generation state adapter
Status: Completed

## 목표와 범위
- [x] selected-search generation state를 local app data에 atomic, restart-safe record로 저장하는 adapter를 TDD로 구현한다.
- [x] malformed/corrupt state record를 typed fail-closed error로 반환한다.
- 제외: index recreation, bootstrap recovery orchestration, desktop UI, candidate decision.

## 방법 선택
- 현재 순간: port/usecase는 create and expected-state replace를 제공하지만 persistence adapter가 없다.
- 대상 언어·실행 단위: adapters filesystem boundary and integration tests.
- 지배적 위험: partial write, stale replacement 또는 corrupt state가 active/healthy로 보이는 것.
- 선택한 방법론·패턴: checksum/versioned single record with atomic replace, existing durable adapter conventions.
- 검증 근거·종료 기준: absent, create/restart readback, expected-state conflict, corrupt record tests pass without generation/path exposure.

## 검증
- [x] RED: adapter test initially failed because the durable generation repository module did not exist.
- [x] GREEN: a versioned checksum record provides absent/create/restart readback and expected-state replacement; stale, malformed and unsupported records stay typed fail-closed.
- [x] REFACTOR: reuses `write_text_atomically` and the repository checksum convention.
- [x] DOCS: adapters source index updated.
- [x] REVIEW: filesystem I/O remains in the adapter; no index recreation, bootstrap recovery or UI behavior was added.

## 결과
- 변경: `DurableSearchProjectionGenerationRepository` stores one atomic, restart-safe generation record under local app data.
- 테스트: `cargo test --locked --offline -p cabinet-adapters --test durable_search_projection_generation_repository_tests` -> PASS (3); targeted `git diff --check` -> PASS.
- 위험/다음: task053 should compose the workspace catalog, durable generation state, reconcile and verified worker/readback in a bootstrap coordinator test before changing desktop startup.
