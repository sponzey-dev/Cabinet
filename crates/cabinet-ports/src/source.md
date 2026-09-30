# Cabinet Ports Source Index

Usecase가 소비하고 adapter가 구현하는 boundary contracts다. 이 디렉터리는 domain value에만 의존하며, database, filesystem, network, framework와 concrete adapter 구현을 소유하지 않는다.

| Path | Responsibility | Boundary / Side effects |
| --- | --- | --- |
| `knowledge_search.rs` | Additive trusted current-knowledge query port/page/result, source kind와 opaque cursor/resource/citation/revision contract | Engine, transport, path와 version locator 없음 |
| `knowledge_read.rs` | Trusted current-only Markdown read contract and safe document value | History, storage path와 version pointer 없음 |
| `knowledge_asset_metadata.rs` | Trusted current-only safe asset metadata read contract | Object bytes, asset ID, storage path와 version locator 없음 |
| `knowledge_access_audit.rs` | Public knowledge access의 content-free operation/outcome/count/latency audit append contract | Body/query/title/URI/token/path/internal ID와 generic audit metadata 없음 |
| `knowledge_access_rate_limit.rs` | Public knowledge access의 opaque local client key와 bounded retry decision contract | Token/query/URI/body와 REST/MCP-specific counter 구현 없음 |
| `local_bearer_credential.rs` | Personal-local bearer secret, explicit one-time reveal, generator and secure credential-store contracts | Secret Debug is redacted; no HTTP/MCP/Keychain/filesystem type or plaintext persistence contract crosses this boundary |
| `knowledge_recent_changes.rs` | Trusted current document/asset changes의 bounded page, opaque cursor, safe change-kind/resource-kind/time/revision contract | Resource kind is explicit so public URI presentation never infers it from change names; Home UI DTO, deleted/history/audit scan, path·internal ID와 transport 없음 |
| `knowledge_recent_changes_projection.rs` | Current document recent-change projection write/remove contract | Replacement requires canonical mutation time; worker-time fabrication, UI/history/audit authority 없음 |
| `knowledge_related.rs` | Trusted current-relation query with opaque resource handles, incoming/outgoing kind and bounded page | Adapter must omit hidden/deleted candidates and fail closed when stale; no path/ID/history relation |
| `search_index.rs`, `asset_search_index.rs` | Legacy search index record/query and canonical asset projection write contracts; document records carry bounded normalized parser-derived tag metadata | Search engine 구현 없음; writer must not read a metadata catalog, parser type와 storage locator 없음 |
| `search_projection_generation.rs` | Pure absent/build/shadow/validation/active and degraded/rebuild/recovery search-generation lifecycle contract | Engine, storage path and adapter I/O 없음; failed validation preserves verified active generation, while an initial failure requires explicit recovery |
| `search_projection_generation_repository.rs` | Durable search-generation state repository contract with create and expected-state replacement | Engine, path and storage format 없음; conflict/corruption must remain fail-closed |
| `search_projection_recovery.rs` | Recovery runner boundary for per-workspace reconcile and rebuilt-projection verification | Engine/filesystem/bootstrap composition 없음; runner failure remains typed and fail-closed |
| `current_workspace_catalog.rs` | Bounded current-workspace identity enumeration for projection recovery | Filesystem/layout 없음; adapter validates identities and fails closed on corruption or limit excess |
| `capture_note_journal.rs` | Capture operation facts의 durable claim/replay contract | Canonical document·metadata 저장과 clock·storage 구현 없음; conflicting replay는 usecase가 fail-closed 처리 |
| `capture_inbox_metadata.rs` | Document-linked Inbox metadata의 pending create/current read/expected-revision replace contract | Markdown/history·storage row 없음; missing/stale/corruption은 typed fail-closed 결과 |
| `capture_inbox_metadata_deletion.rs` | Idempotent post-current-delete capture metadata cleanup contract | Current catalog, version history and shared assets are outside this port; unavailable/corrupt cleanup remains typed |
| `capture_inbox_query.rs` | Bounded newest-first, status-filtered Inbox metadata page reader contract | Adapter owns opaque cursor/index; body, history, path and UI preference authority 없음 |
| `capture_note_draft.rs` | One pending quick-capture draft's immutable facts, bounded Markdown body, durable load/save and explicit discard contract | Temporary recovery data only; adapter owns storage and never logs body or exposes a public transport response |
| `capture_note_operation_state.rs` | Immutable capture facts, optional committed version receipt와 lifecycle state의 durable create/read/expected-state replace contract | Body/draft/path·storage implementation 없음; stale/missing/corruption은 fail-closed 결과 |
| `capture_note_execution.rs` | Canonical Markdown commit, projection handoff와 current readback boundary for CaptureNote | Existing revision/projection adapters compose it; FTS engine, filesystem, Tauri와 body logging 없음 |
| `document_revision_commit.rs` | Current revision commit/recovery와 operation journal의 명시적 lifecycle/result contract | Restore-only `RecoveryRequired`는 published version identity를 보존하지만 terminal success가 아니며, 저장 형식·projection I/O는 adapter 책임 |
| `asset_search_projection_work.rs` | Additive durable queue port for typed asset search projection work | Document/version queue와 분리; adapter owns persistence and work execution |
| `asset_search_projection_recovery.rs` | Durable fallback intent port for asset work rejected by the primary queue | Raw metadata/locator 없음; replay completion is explicit and fail-closed |
| `permission_aware_query.rs`, `document_*.rs` | Current document and permission-aware query boundaries | Authorization policy implementation 없음 |
| `*_repository.rs`, `*_store.rs` | Durable aggregate and object persistence ports; asset metadata catalog has explicit fail-closed additive removal and archive boundaries | Storage driver 없음; canonical removal/archive is not implied for read-only adapters |
| `*_projection*.rs`, `projection_*.rs` | Rebuildable projection read/write and repair ports | Projection worker 구현 없음 |
| `projection_work_clock.rs` | Explicit immutable timestamp source for canonical projection-work enqueue | Runtime global clock/environment access 없음 |
| `auth.rs`, `retrieval.rs`, `ai.rs`, `connector.rs` | Authentication, retrieval, AI와 connector integration ports | Provider credential·network 호출 없음 |
| `canvas_*.rs`, `graph_*.rs`, `link_*.rs` | Canvas, graph와 document relation query ports | UI rendering과 graph storage 없음 |
