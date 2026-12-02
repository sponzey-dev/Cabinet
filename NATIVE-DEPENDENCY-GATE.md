# Native Quick-Capture Dependency Gate

This gate records the P2 macOS personal-local quick-capture dependency decision and historical verification. It does not itself add dependencies or enable capabilities. The 2026-08-18 user acceptance below applies to that package, not the latest RC. Current certification and pending clean-machine approval are owned by [MVP_RELEASE.md](.docs/release/evidence.md).

| Capability | Candidate | License evidence | macOS / permission boundary | Decision |
| --- | --- | --- | --- | --- |
| Global shortcut (`⌥⌘N`) | `tauri-plugin-global-shortcut` `=2.3.2`, macOS Cargo target only | Official Tauri plugin workspace is `Apache-2.0 OR MIT`; compatible with the repository’s GPL-3.0-only distribution and separate written commercial-license policy | macOS supported. Register in the Rust desktop boundary only; no webview plugin command is granted. It does not require Accessibility, background clipboard, login-item, or helper-process permission. | Approved and pinned |
| Status-bar menu | Existing Tauri/tray runtime (`tauri` with `tray-icon` feature / resolved `tray-icon`) | Existing direct dependency notice records `tauri` as `Apache-2.0 OR MIT`; retain the resolved third-party notice at release review | App-running mode only. Status-bar and shortcut use the same single quick-capture window request; main-window close hides and explicit quit stops shortcut/tray registration. No login item, Accessibility, or background clipboard permission. | Implemented and user-verified in unsigned macOS package |
| Clipboard capture | No native clipboard-manager dependency | Not applicable | Input surface accepts keyboard text and explicit browser/editor paste only. It must not read background clipboard content. | Explicitly excluded |

Evidence checked on 2026-08-18:

- [Official Tauri global-shortcut plugin repository](https://github.com/tauri-apps/tauri-plugin-global-shortcut): macOS support and MIT/Apache-2.0 licensing.
- [Official Tauri global-shortcut documentation](https://v2.tauri.app/plugin/global-shortcut/): commands are permission-gated by default. P2 uses the native Rust boundary and therefore does not add webview permission grants.
- [apps/desktop/src-tauri/Cargo.toml](apps/desktop/src-tauri/Cargo.toml): Tauri/tray-capable desktop runtime and the pinned global-shortcut dependency are declared; no clipboard-manager dependency is declared.
- [README.md](README.md): repository GPL-3.0-only open-source path and separate written commercial-license policy.

The exact version and third-party notice are recorded in `README.md`. Registration collision/fallback and one-window focus are covered by native tests; the user verified `⌥⌘N`, status-bar entry and explicit quit in the unsigned macOS package on 2026-08-18.
