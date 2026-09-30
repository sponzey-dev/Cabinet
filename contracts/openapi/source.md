# OpenAPI Contract Source Index

| Path | Responsibility | Boundary / Side effects |
| --- | --- | --- |
| `v1-knowledge.yaml` | Immutable v1 read-only declaration for search, current read, related relations and stable public errors | Contract artifact only; no listener, authentication implementation, write path, raw error detail or storage locator |
| `v2-knowledge.yaml` | Additive v2 personal-local read-only declaration for search, document/asset reads, relations, recent changes, safe errors and bearer scope requirements | Contract artifact only; no listener, credential implementation, write path, raw error detail or storage locator |
