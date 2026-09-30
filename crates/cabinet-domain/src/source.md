# Cabinet Domain Source Index

순수 도메인 계층이다. 외부 framework, 저장소, filesystem, network, 환경 설정과 transport에 의존하지 않으며, 유스케이스와 adapter가 소비할 비즈니스 값·규칙·상태 전이만 둔다.

| Path | Responsibility | Boundary / Side effects |
| --- | --- | --- |
| `lib.rs` | Domain module export와 layer 진단 | 외부 I/O 없음 |
| `access_context.rs` | Authentication 이후 trusted actor/workspace/audience/scope value | Credential·transport·request payload를 소유하지 않음 |
| `workspace.rs` | Workspace identity, logical path, product mode와 capability/release policy | Platform·transport·storage 구현을 모름 |
| `document*.rs` | Document value, revision, diff query와 diff operation 규칙 | Canonical document semantics만 소유 |
| `asset*.rs` | Asset value, catalog lifecycle, import와 attachment snapshot 규칙 | Asset bytes와 storage I/O를 소유하지 않음 |
| `asset_search_projection_work.rs` | Asset metadata search projection upsert/delete identity, resumable work state, and durable post-commit recovery intent | Document/version identity, metadata fields, storage locator and I/O 없음 |
| `attachment*.rs` | Attachment operation과 snapshot mutation 상태 | Durable association I/O를 소유하지 않음 |
| `link.rs`, `graph.rs` | Document relation과 graph value 규칙 | Projection 저장·rendering 없음 |
| `canvas.rs` | Canvas node, edge와 geometry value 규칙 | UI layout runtime 없음 |
| `capture_note.rs` | Quick Capture의 immutable facts, committed version receipt, Inbox expected-revision 상태와 pure lifecycle transition | Document commit, metadata 저장, clock·UI·platform I/O 없음 |
| `permission.rs`, `user.rs`, `group.rs` | Subject, role와 permission decision 규칙 | Identity provider와 repository 없음 |
| `session.rs`, `realtime.rs`, `collaboration.rs` | Session, room과 collaboration protocol-independent values | Connection runtime 없음 |
| `tool.rs`, `retrieval.rs`, `embedding.rs`, `ai.rs` | Tool, retrieval, embedding과 AI domain contracts | Vendor SDK·model invocation 없음 |
| `connector.rs`, `webhook.rs` | External connector와 webhook domain values | Network delivery 없음 |
| `workflow.rs` | Review/publish workflow state rules | Persistence와 notification 없음 |
| `document_lock.rs`, `comment.rs` | Lock과 comment domain rules | API/DB 없음 |
| `audit.rs`, `field_debug.rs`, `notification.rs` | Audit, debug scope와 notification values | Log sink와 delivery 없음 |
| `backup.rs`, `version.rs` | Backup manifest schema/data-class compatibility and version domain values | Schema 2 adds authoritative capture Inbox metadata while schema 1 remains readable; archive/version storage 없음 |
| `projection_*.rs` | Rebuildable projection work와 repair states; work identity can carry an immutable canonical mutation timestamp | Projection engine와 clock I/O 없음 |
