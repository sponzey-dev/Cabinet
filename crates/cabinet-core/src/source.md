# Cabinet Core Source Index

Composition-neutral core utilities shared by local app and server entrypoints. It may compose inward domain, port and usecase contracts, but owns no product transport or storage adapter.

| Path | Responsibility | Boundary / Side effects |
| --- | --- | --- |
| `performance.rs` | Generic performance samples plus deterministic, content-safe P1 corpus descriptors, required relevance/permission/pagination/concurrency scenarios, reproducible measurement protocol, local-10k/shared-100k SLO, current→version/version→version diff and restore-preview targets, Inbox-page and durable-capture targets, and freshness evidence policy | Pure measurement policy; no corpus materialization, benchmark runner, search engine or release certification side effect |
| `public_knowledge_schema.rs` | Immutable v1 and additive v2 read-only operation, safe field, opaque URI and error-meaning catalogs | Transport-neutral contract; excludes serialization, listener, write operation and raw locator fields |
| `v2_public_resource_uri.rs` | Shared typed v2 public URI encode/parse/decode contract | Converts only opaque knowledge handles and document/asset kind; no transport I/O, storage lookup, path or internal-ID exposure |
| `../tests/public_knowledge_openapi_tests.rs`, `../tests/public_knowledge_v2_openapi_tests.rs` | Verifies static OpenAPI declarations remain aligned with their public knowledge catalog | Contract test only; does not create an HTTP listener |
| `config.rs`, `server_config.rs` | Bootstrap-time configuration validation and composition values | Runtime environment reads remain at composition boundary |
| `first_run.rs`, `migration.rs` | Local bootstrap and migration coordination, including fail-closed unknown/future migration ledger refusal | Delegates durable work through ports/usecases |
| `logging.rs` | Product, field-debug and development logging policy helpers | No document body, query, path or credential logging |
