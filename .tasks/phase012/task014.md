# 작업 014: Backup manifest adapter contract synchronization
Status: Completed

## 목표와 범위
- [x] native ordered schema-v2 9-entry manifest와 legacy schema-v1 8-entry manifest를 TypeScript transport가 fail-closed로 구분해 수용한다.
- [x] completed backup operation이 `Ready` manifest와 loaded catalog로 이어짐을 contract test로 고정한다.
- 제외: native package schema, timeout 증가, backup lifecycle redesign, manual GUI acceptance.

## 방법 선택
- 현재 순간: native runtime은 `capture_inbox_metadata`를 포함한 schema-v2 9 entry를 반환하지만 desktop transport는 schema-v1만 허용해 bridge failure가 된다. schema-v1 8-entry backup은 compatibility로 보존해야 한다.
- 대상 언어·실행 단위: TypeScript Tauri transport, desktop backup controller, manifest presenter, focused desktop tests.
- 지배적 위험: v2 allowlist만 늘려 legacy v1 backup을 깨거나 UI type·label·progress fixture가 뒤처져 completed package를 다시 실패나 안전하지 않은 fallback으로 보이게 하는 것.
- 선택한 방법론·패턴: TDD; native ordered manifest를 consumer-owned closed transport contract로 명시한다.
- 검증 근거·종료 기준: v1 8-entry·v2 9-entry RED fixture가 transport parse, controller `Ready`, catalog load와 user-safe presentation을 통과한다.

## 검증
- [x] RED: `capture_inbox_metadata` 및 `schemaVersion=2` native-order manifest가 current transport/controller tests에서 실패함을 재현했다.
- [x] GREEN: data-class union, schema-aware parser allowlist, controller fixture/progress와 presenter label을 최소 변경으로 동기화하고 focused tests를 통과했다 (39).
- [x] REFACTOR: legacy/current fixtures를 test-local helper로 분리하고 focused tests를 재실행했다.
- [x] DOCS: `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`에 v1/v2 local IPC manifest boundary와 coverage를 반영했다.
- [x] REVIEW: unknown/sensitive manifest fields는 계속 fail-closed이며 package ID/path/content를 UI 또는 evidence에 새로 노출하지 않음을 확인했다.

## 결과
- 변경: schema-aware v1/v2 manifest transport, Inbox metadata label, native-scale controller fixtures
- 테스트: focused desktop TypeScript -> PASS (39); fresh unsigned app/DMG build -> PASS; packaged UI initial advanced past BackupCreate and stopped at CanvasTextEdit (`PHASE017_PACKAGED_UI_CANVAS_TEXT_EDIT_FAILED`)
- 문서: `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`
- 위험/다음: task015 owns the new CanvasTextEdit failure; restart remains unrun because initial did not pass.
