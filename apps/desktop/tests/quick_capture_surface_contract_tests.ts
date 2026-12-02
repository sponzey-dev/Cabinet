import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";

test("quick-capture is an explicit plain-text IPC surface with safe response states", async () => {
  const source = await readFile(new URL("../src/quick_capture_surface.ts", import.meta.url), "utf8");
  assert.match(source, /execute_desktop_quick_capture/);
  assert.match(source, /createElement\("textarea"/);
  assert.match(source, /QUICK_CAPTURE_RECOVERY_REQUIRED/);
  assert.match(source, /onKeyDown/);
  assert.match(source, /event\.metaKey \|\| event\.ctrlKey/);
  assert.match(source, /event\.key === "Enter"/);
  assert.match(source, /load_desktop_quick_capture_draft/);
  assert.match(source, /discard_desktop_quick_capture_draft/);
  assert.match(source, /save_desktop_quick_capture_draft/);
  assert.match(source, /open_desktop_quick_capture_document/);
  assert.doesNotMatch(source, /clipboard\.readText|navigator\.clipboard/);
});

test("quick-capture has a focused editor hierarchy that remains usable in its small window", async () => {
  const [surface, styles, host] = await Promise.all([
    readFile(new URL("../src/quick_capture_surface.ts", import.meta.url), "utf8"),
    readFile(new URL("../public/styles.css", import.meta.url), "utf8"),
    readFile(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8"),
  ]);

  assert.match(surface, /className: "quick-capture-header"/);
  assert.match(surface, /className: "quick-capture-editor"/);
  assert.match(surface, /className: "quick-capture-actions"/);
  assert.match(surface, /className: "quick-capture-submit"/);
  assert.match(surface, /"aria-label": "빠른 입력 내용"/);
  assert.match(surface, /⌘↵로 바로 저장/);
  assert.match(styles, /body:has\(\.quick-capture-surface\)/);
  assert.match(styles, /body:has\(\.quick-capture-surface\) \{ min-width: 0; overflow: hidden;/);
  assert.match(styles, /\.quick-capture-surface \{/);
  assert.match(styles, /\.quick-capture-editor textarea \{/);
  assert.match(styles, /\.quick-capture-submit \{/);
  assert.match(styles, /@media \(prefers-reduced-motion: reduce\)/);
  assert.match(host, /\.inner_size\(520\.0, 520\.0\)/);
});

test("desktop entry uses the quick-capture window mode instead of mounting the workspace shell", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  assert.match(source, /isQuickCaptureWindow\(\)/);
  assert.match(source, /QuickCaptureSurface/);
});
