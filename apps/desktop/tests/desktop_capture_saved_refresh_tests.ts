import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";
import { ReactCaptureRefreshNotice } from "../src/react_capture_refresh_notice.ts";
import { CAPTURE_SAVED_EVENT, subscribeDesktopCaptureSaved, type DesktopCaptureSaved } from "../src/desktop_capture_saved_refresh.ts";

const notification = (documentId = "captured"): DesktopCaptureSaved => ({ workspaceId: "workspace-1", documentId, projectionReady: true });
const flush = () => new Promise<void>(resolve => setImmediate(resolve));

test("capture saved event refreshes current workspace and rejects wrong scope or raw content", async () => {
  let handler: ((event: { payload: unknown }) => void) | undefined;
  const seen: DesktopCaptureSaved[] = [];
  const release = await subscribeDesktopCaptureSaved(async (name, onEvent) => { assert.equal(name, CAPTURE_SAVED_EVENT); handler = onEvent; return () => {}; }, "workspace-1", async value => { seen.push(value); }, () => assert.fail("refresh unexpectedly failed"));
  assert.ok(handler, "normal root must subscribe to the saved event");
  for (const value of [{ ...notification(), workspaceId: "other" }, { ...notification(), body: "private" }, { ...notification(), documentId: "" }, { ...notification(), projectionReady: "yes" }]) handler({ payload: value });
  await flush(); assert.equal(seen.length, 0);
  handler({ payload: notification() }); await flush();
  assert.deepEqual(seen, [notification()]); release();
});

test("capture refresh coalesces queued events and releases the listener without further refresh", async () => {
  let handler: ((event: { payload: unknown }) => void) | undefined;
  let releaseFirst!: () => void;
  const first = new Promise<void>(resolve => { releaseFirst = resolve; });
  let unsubscribed = 0;
  const seen: string[] = [];
  const release = await subscribeDesktopCaptureSaved(async (_name, onEvent) => { handler = onEvent; return () => { unsubscribed += 1; }; }, "workspace-1", async value => { seen.push(value.documentId); if (seen.length === 1) await first; }, () => assert.fail("unexpected failure"));
  assert.ok(handler);
  handler({ payload: notification("first") }); handler({ payload: notification("second") }); handler({ payload: notification("latest") });
  assert.deepEqual(seen, ["first"]);
  releaseFirst(); await flush(); assert.deepEqual(seen, ["first", "latest"]);
  release(); release(); handler({ payload: notification("after-dispose") }); await flush();
  assert.equal(unsubscribed, 1); assert.deepEqual(seen, ["first", "latest"]);
});

test("failed capture refresh reports only the safe identity and remains available for the next event", async () => {
  let handler: ((event: { payload: unknown }) => void) | undefined;
  const errors: DesktopCaptureSaved[] = [];
  const release = await subscribeDesktopCaptureSaved(async (_name, onEvent) => { handler = onEvent; return () => {}; }, "workspace-1", async () => { throw new Error("private source and absolute path"); }, value => { errors.push(value); });
  assert.ok(handler); handler({ payload: notification() }); await flush();
  assert.deepEqual(errors, [notification()]); assert.equal(JSON.stringify(errors).includes("private"), false); release();
});

test("normal Tauri capture publishes after commit and emits the root saved event", async () => {
  const host = await readFile(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
  const command = host.slice(host.indexOf("fn execute_desktop_quick_capture("), host.indexOf("fn load_desktop_quick_capture_draft("));
  assert.match(command, /execute_with_publication/);
  assert.match(command, /spawn_blocking/);
  assert.match(command, /run_once\(\)/);
  assert.ok(command.includes(CAPTURE_SAVED_EVENT));
  assert.doesNotMatch(command, /println!|request\.text|readEnvironment/);
});

test("root capture refresh uses current queries and reuses Inbox refresh without forcing a route", async () => {
  const root = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  assert.ok(root.includes("subscribeDesktopCaptureSaved"), "root must subscribe to the native saved event");
  assert.ok(/refreshRevision:\s*inboxRefreshRevision/.test(root), "root must invalidate its Inbox surfaces");
  const start = root.indexOf("const refreshCapturedDocument");
  assert.ok(start >= 0);
  const refresh = root.slice(start, root.indexOf("useEffect(", start));
  assert.match(refresh, /loadHome\(true\)/);
  assert.match(refresh, /synchronizeDocumentKnowledgeSurfaces/);
  assert.match(refresh, /setInboxRefreshRevision/);
  assert.doesNotMatch(refresh, /requestDesktopRoute|execute_desktop_quick_capture/);
});

test("capture refresh feedback offers a safe retry and leaves saved state quiet", () => {
  const ready = renderToStaticMarkup(React.createElement(ReactCaptureRefreshNotice, { state: "Ready", onRetry() {} }));
  assert.equal(ready, "");
  const failed = renderToStaticMarkup(React.createElement(ReactCaptureRefreshNotice, { state: "Failed", onRetry() {} }));
  assert.ok(failed.includes("다시 확인"));
  assert.ok(failed.includes('data-action="retry-capture-refresh"'));
  const refreshing = renderToStaticMarkup(React.createElement(ReactCaptureRefreshNotice, { state: "Refreshing", onRetry() {} }));
  assert.ok(refreshing.includes('role="status"'));
  assert.doesNotMatch(failed + refreshing, /documentId|workspaceId|projection|operation|\/Users\//);
});

test("capture feedback retry dispatches only its injected refresh callback", async () => {
  const { root, restore } = createMilkdownTestDomRoot(); const reactRoot = createRoot(root);
  let refreshes = 0;
  try {
    flushSync(() => reactRoot.render(React.createElement(ReactCaptureRefreshNotice, { state: "Failed", onRetry() { refreshes += 1; } })));
    const retry = root.querySelector<HTMLButtonElement>('[data-action="retry-capture-refresh"]');
    assert.ok(retry); flushSync(() => retry.click());
    assert.equal(refreshes, 1);
  } finally { flushSync(() => reactRoot.unmount()); await flush(); restore(); }
});
