# Desktop Tauri Shell Source Index

Tauri desktop composition root, bundle configuration, and native integration tests live here. Product rules remain in the common domain/usecase crates; this boundary owns desktop bootstrap and package metadata only.

| Path | Responsibility | Boundary / Side effects |
| --- | --- | --- |
| `tauri.conf.json` / `capabilities/default.json` | Desktop product, bundle, macOS deployment, approved app icon, CSP, full-text third-party notice resource, and main-window capability metadata | Tauri build-time security/configuration boundary; the notice resource is generated from locked dependency evidence before package build |
| `icons/sponzey-cabinet-icon-v1.png` / `icons/sponzey-cabinet-icon-v1.icns` | User-approved release icon source and its macOS bundle representation | Binary bundle input; the Tauri bundle configuration consumes only the `.icns` representation |
| `Cargo.toml` | Native shell crate and desktop adapter dependencies | Rust package boundary |
| `build.rs` | Tauri build integration | Build-time Tauri code generation |
| `src/` | Tauri command composition, desktop platform adapters, and package-only synthetic smoke entrypoints | Native runtime, app-data, Keychain, dialogs, and shortcuts; document authoring/mutation runtimes share per-document guards through event handoff, while restore crash boundaries remain recoverable before and after terminal journal completion. `packaged_data_preservation_smoke` runs only for an explicit temp-profile CLI mode and refuses paths outside its named direct temp child |
| `tests/` | Tauri runtime, transport, package, performance, and bundle-config contracts | Filesystem-backed fixtures cover document event-sink handoff/terminal process interruption, independent-runtime serialization, `shared_attachment_restore_backup_roundtrip_e2e` import→two-document shared link→unlink→historical restore→workspace backup/restore→runtime restart readback including linked-document titles, and `packaged_data_preservation_smoke_tests` which relaunches the compiled binary for durable current/history/title/association/object/Graph/Canvas verification. Packaged UI diagnostics remain non-sensitive; local REST uses a synthetic in-memory credential store |
