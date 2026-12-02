# 개발 루프 컨텍스트
Plan-SHA256: d6a92b57395d1f56460378aa90b6d2240d228f6447523eafd85ed5f96da53272
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS personal-local 기능 계약을 실패·복구·재시작 증거까지 완성하고 주요 문서의 범위·상태·근거를 일치시킨다.
현재 단계: Phase 6 — 검색과 기존 REST read/search 회귀 (REQ-11/21)
다음 우선순위: current-only indexed document/asset search, projection freshness/repair, REST/UI result parity, opt-in/scope/audit/rate failure boundaries, bounded pagination and current-source performance targets를 검증한다.
인수 기준:
- document current body is canonical Markdown source; title derives from its first line under the current authoring contract.
- current read and history read remain distinct and durable after restart.
- stale expected-version failures do not append a current revision or alter attachments.
- Milkdown is a presentation adapter; CodeMirror is only the explicit raw-source modal, and cancel never changes the canonical body.
- Apply sends the complete Markdown source through the existing authoring callback; tested code/blockquote/callout/raw HTML remain exact source through cancel and apply.
- Restore preview is read-only; apply requires the preview's expected current version and appends a new version without overwriting its target/history. Task008 focused evidence passed 42/42 across usecase/native suites.
- Successful restore current body/title, attachment association and dependent projections agree after durable readback and process restart; `shared_attachment_restore_backup_roundtrip_e2e` verifies body/current/history, shared associations and linked-document titles after backup restore and runtime reopen.
- Restore append/current/projection failures remain non-successful and recover by restart + same operation without duplicate versions; task009 current-source recovery suites pass 35/35.
- Current document delete uses an exact expected-version guard, preserves version history/shared assets and converges current/catalog/projections after restart; task010 current-source/runtime/restart/UI tests passed 138/138.
- Graph document nodes use current catalog authority and relation edges use current projections; task011 focused current-source suites passed 121/121, including Global/Local parity, stale/deleted exclusion, bounded Markdown tag parsing, safe filter/group queries and topology/layout invariance under presentation preferences.
- Canvas node/edge/geometry/viewport records use explicit revisions and converge after restart without mutating document/asset ownership; task012 focused current-source tests passed 116/116. Archive is terminal, while durable corruption recovery is tested separately.
- Search and existing opt-in loopback REST read/search use current-only indexed authority, bounded results and idempotent freshness recovery; no new API or MCP scope (task013 validation target).
- 변경된 Rust/usecase/adapter/desktop 경계 test와 `git diff --check`가 통과한다.
적용 규칙:
- TDD, Layered/Clean Architecture, 소비 계층의 port와 외부→내부 의존 방향을 지킨다.
- 첨부 flow는 명시 상태·error code·idempotent operation identity를 사용한다.
- React/CodeMirror are desktop presentation concerns; no editor implementation type enters domain/usecase/Tauri storage contracts.
- 성공 판정은 durable state/readback과 일치해야 하며 실패 경로에서 사용자 자료를 건드리지 않는다.
- Product/Field Debug/Development log 분리와 민감정보 금지를 지킨다.
- 실제 사용자 파일·Keychain·MCP·타 플랫폼은 사용하지 않는다.
문서 계약:
- domain/usecase/adapter/desktop `source.md`와 가까운 contract docs를 변경 범위에 맞춰 동기화한다.
- 요구 상태는 PROJECT, package identity evidence는 MVP_RELEASE가 소유한다.
- 완료 task/state/context는 새 plan과 AGENTS hash에 맞춘다.
미확정:
- Verify task013's search freshness/current-only/REST parity and performance boundaries against current source.
