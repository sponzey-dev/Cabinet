# Desktop Tauri Shell Source Index

Tauri desktop composition root, bundle configuration, and native integration tests live here. Product rules remain in the common domain/usecase crates; this boundary owns desktop bootstrap and package metadata only.

| Path | Responsibility | Boundary / Side effects |
| --- | --- | --- |
| `tauri.conf.json` / `capabilities/default.json` | Desktop product, bundle, macOS deployment, approved app icon, CSP, full-text third-party notice resource, and main-window capability metadata | Tauri build-time security/configuration boundary; the notice resource is generated from locked dependency evidence before package build |
| `icons/sponzey-cabinet-icon-v1.png` / `icons/sponzey-cabinet-icon-v1.icns` | User-approved release icon source and its macOS bundle representation | Binary bundle input; the Tauri bundle configuration consumes only the `.icns` representation |
| `Cargo.toml` | Native shell crate and desktop adapter dependencies | Rust package boundary |
| `build.rs` | Tauri build integration | Build-time Tauri code generation |
| `src/` | Tauri command composition and desktop platform adapters | Native runtime, app-data, Keychain, dialogs, and shortcuts; document authoring/mutation runtimes share per-document guards through event handoff, while restore crash boundaries remain recoverable before and after terminal journal completion |
| `tests/` | Tauri runtime, transport, package, performance, and bundle-config contracts | Filesystem-backed test fixtures include real document event-sink handoff/terminal process interruption and independent-runtime create/update serialization/readback; packaged UI smoke failure-stage contracts keep image-preview window/load/geometry/visibility diagnostics stable and non-sensitive and pin local REST smoke to an in-memory credential store with synthetic response readback while production composition retains Keychain |
