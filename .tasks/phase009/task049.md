# 작업 049: P1 bootstrap recovery workspace catalog contract
Status: Completed

## 목표와 범위
- [x] selected-search recovery가 canonical current documents를 재구축할 모든 workspace를 열거하는 책임과 최소 port 경계를 확정한다.
- [x] existing document catalog, desktop bootstrap, restore/migration 경로가 제공하는 authority를 비교하고 durable recovery status의 owner를 결정한다.
- 제외: automatic repair 구현, index 파일 삭제, history scan, license/engine 최종 선택, package release claim.

## 방법 선택
- 현재 순간: corruption은 fail-closed하고 `reconcile_current(workspace_id, limit)`은 canonical handoff를 제공하지만 bootstrap에는 workspace enumeration과 recovery status owner가 없다.
- 대상 언어·실행 단위: ports/usecase, local adapter 및 desktop composition boundary.
- 지배적 위험: filesystem layout을 desktop UI가 직접 해석하거나, empty index를 healthy로 노출하거나, 별도 recovery truth를 만들어 canonical current authority가 분산되는 것.
- 선택한 방법론·패턴: read-only contract audit 후, 다음 TDD 구현이 사용할 input/output·failure·durable state owner를 task result에 기록한다.
- 검증 근거·종료 기준: one proposed port and composition owner can enumerate only current-workspace identities; enumeration failure is fail-closed; status survives restart without source/body/path exposure.

## 검증
- [x] RED: `DesktopProjectionRuntime::new` opens the selected SQLite directly and `reconcile_current` requires a caller-supplied workspace id, so bootstrap cannot determine all targets after a corrupt index.
- [x] GREEN: add a consumer-owned `CurrentWorkspaceCatalog` port returning bounded validated `WorkspaceId`s; its local adapter may enumerate only canonical `authoring-current` workspace directories, decode/validate them, sort deterministically and fail closed on symlink/corruption/limit error. `ReconcileCurrentProjectionsUsecase` remains the per-workspace canonical handoff.
- [x] GREEN: do not reuse document-scoped `ProjectionRepairOperation` for whole-index repair. Persist selected-index generation/recovery state behind a dedicated search-generation repository at the adapter boundary; the existing pure `SearchProjectionGeneration` state machine is the domain-neutral transition authority.
- [x] REFACTOR: not required for audit.
- [x] DOCS: task/state only; public contract implementation will update ports/adapters source indexes.
- [x] REVIEW: bootstrap receives the workspace catalog and generation repository by composition, transitions to unavailable/rebuilding before opening/querying the replacement projection, reconciles each workspace, runs durable work, verifies readback, and only then activates. Enumeration/state failure remains fail-closed; no history/full-query scan.

## 결과
- 변경: no product code; next TDD seam is `CurrentWorkspaceCatalog` port plus local canonical-current adapter.
- 테스트: task047 corruption characterization and task048 `reconcile_current` source audit support the RED result; no behavior changed.
- 위험/다음: task050 should add only the bounded workspace catalog contract/adapter tests first. Generation persistence and bootstrap orchestration remain separate to keep Tidy First boundaries.
