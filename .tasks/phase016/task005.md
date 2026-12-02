# 작업 005: expected-version 복원 command 경로
Status: Completed

## 목표와 범위
- [x] restore preview가 현재 version을 expected-current guard로 노출하고, command가 preview 뒤 current 변경을 감지하면 write 없이 conflict한다.
- [x] 성공 복원은 target snapshot을 덮어쓰지 않고 새 version으로 append하며, 복원 직전 current와 기존 history를 유지한다.
- [x] 성공 response 이전에 current·첫 줄 파생 제목·기본 파생 projection이 durable readback으로 확인된다.
- 제외: 중간 저장소 장애 복구 journal/restart, 첨부 snapshot failure matrix, UI 시각 변경, user app-data.

## 방법 선택
- 현재 순간: 문서 save/title/history과 diff pair/Unicode line alignment의 focused tests가 통과했다. 남은 Phase 2 risk는 stale restore command와 비파괴 append semantics다.
- 대상 언어·실행 단위: restore preview/apply usecase와 `DesktopDocumentAuthoringRuntime`; desktop controller/presenter tests.
- 지배적 위험: preview 이후 바뀐 current를 덮어쓰거나 target history를 수정해 version lineage를 잃는 것.
- 선택한 방법론·패턴: TDD. conflict no-write assertion 및 successful append/history readback을 우선 실행하고, 기존 계약이 충분하면 evidence-only로 닫는다.
- 검증 근거·종료 기준: expected current token을 command guard로 검증, conflict 시 current/history/projection 모두 unchanged, success 시 새 unique current version과 target body 및 preserved previous current/history.

## 검증
- [x] BASELINE: restore usecase 15 tests, native authoring runtime 18, desktop restore/controller/presentation 17 all passed.
- [x] RED/contract assessment: success append and stale expected-current check existed; added explicit runtime assertions that conflict leaves current version/body, history count and projection queue unchanged.
- [x] GREEN: the added assertions pass; no production change was needed.
- [x] REFACTOR: Not required.
- [x] DOCS: task records the evidence; no source ownership change.
- [x] REVIEW: stale command result is a stable conflict with zero version append/projection work; current target history and current remain durable.

## 결과
- 변경: strengthened `restore_preview_reads_authoritative_current_pointer_and_rich_diff` with readback assertions after stale conflict. Production behavior already met expected-version conflict and append rules.
- 테스트: restore focused usecase 15/15; native `document_authoring_runtime_tests` 18/18 (including targeted stale conflict test); desktop restore/presentation/request-context/controller 17/17 PASS.
- 문서: no production/source responsibility change; task evidence only.
- 위험/다음: repeated same-operation recovery and failure after restore append/current/projection handoff remain; task006 verifies journal/idempotency and restart repair.
