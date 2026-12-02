import assert from "node:assert/strict";
import test from "node:test";
import React from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { InboxSurface } from "../src/inbox_surface.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

const flush = () => new Promise<void>(resolve => setImmediate(resolve));
const empty = { ok: true, items: [], retryable: false };
const populated = { ok: true, items: [{ completionToken: "opaque-completion", title: "새 기록", capturedAt: 1, status: "pending" }], retryable: false };

test("a saved capture refresh revision reloads Inbox without remounting or changing routes", async () => {
  const { root, restore } = createMilkdownTestDomRoot(); const reactRoot = createRoot(root);
  let calls = 0;
  const invoke = async () => { calls += 1; return calls === 1 ? empty : populated; };
  try {
    flushSync(() => reactRoot.render(React.createElement(InboxSurface, { invoke, refreshRevision: 0 })));
    await flush(); assert.equal(calls, 1);
    flushSync(() => reactRoot.render(React.createElement(InboxSurface, { invoke, refreshRevision: 1 })));
    await flush(); assert.equal(calls, 2, "sibling capture needs a new Inbox query");
    assert.ok(root.textContent?.includes("처리 전"));
  } finally { flushSync(() => reactRoot.unmount()); await flush(); restore(); }
});

test("an older Inbox response cannot overwrite the result after a capture refresh", async () => {
  const { root, restore } = createMilkdownTestDomRoot(); const reactRoot = createRoot(root);
  let finishFirst!: (response: typeof empty) => void;
  let calls = 0;
  const invoke = async () => { calls += 1; return calls === 1 ? new Promise<typeof empty>(resolve => { finishFirst = resolve; }) : populated; };
  try {
    flushSync(() => reactRoot.render(React.createElement(InboxSurface, { invoke, refreshRevision: 0 })));
    await flush();
    flushSync(() => reactRoot.render(React.createElement(InboxSurface, { invoke, refreshRevision: 1 })));
    await flush(); assert.equal(calls, 2);
    finishFirst(empty); await flush();
    assert.ok(root.textContent?.includes("처리 전"), "stale empty query must not erase the new capture");
  } finally { finishFirst?.(empty); await flush(); flushSync(() => reactRoot.unmount()); await flush(); restore(); }
});
