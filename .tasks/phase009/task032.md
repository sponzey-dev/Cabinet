# 작업 032: P1 release evidence and status-document synchronization
Status: Completed

## 목표와 범위
- [x] selected FTS5 release evidence, active-plan status and capability boundary are aligned across authoritative P1 status documents.
- [x] current macOS-local certification and shared offline MCP evidence remain explicitly distinct.
- 제외: server listener deployment, deferred platform implementation, unrelated product-document rewrite.

## 방법 선택
- 현재 순간: task031 has current selected-composition local 10k and shared 100k release measurements; status documents may still describe P0 or candidate-only search.
- 대상 언어·실행 단위: Markdown release/status documents and existing focused verification commands.
- 지배적 위험: shared offline mapper evidence is incorrectly presented as server release certification, or stale P0 status survives P1 implementation.
- 선택한 방법론·패턴: documentation characterization followed by focused fact synchronization; no product behavior changes.
- 검증 근거·종료 기준: every changed status/capability claim points to selected adapter tests and preserves deferred boundaries.

## 검증
- [x] RED: `README.md`, `PROJECT.md`, `ROADMAP.md` and `SCHEDULE.md` still presented P0 as active or lacked selected-composition evidence.
- [x] GREEN: synchronized P1 FTS5 status and local/shared measured boundaries in the minimum authoritative documents.
- [x] REFACTOR: retained macOS-local certification as the sole release claim and named shared MCP evidence as in-process/offline only.
- [x] DOCS: source/status documents, task and state are current.
- [x] REVIEW: no listener, server deployment, deferred platform or product scope was activated.

## 결과
- 변경: `README.md`, `PROJECT.md`, `ROADMAP.md`, `SCHEDULE.md` and platform source index now identify P1 selected FTS5 evidence without expanding release scope.
- 테스트: PASS targeted Markdown stale-status scan and `git diff --check` for task paths; code evidence is task031's focused/release test suite.
- 문서: Completed.
- 위험/다음: P1 final release gate still requires its broader clean-install/package/workspace regression evidence; shared offline mapper remains non-deployment evidence.
