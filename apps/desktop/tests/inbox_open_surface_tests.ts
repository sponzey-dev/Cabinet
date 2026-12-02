import assert from "node:assert/strict";
import test from "node:test";
import React from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { readFile } from "node:fs/promises";
import { InboxSurface } from "../src/inbox_surface.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

const flush = () => new Promise<void>(resolve => setImmediate(resolve));
const row = (token = "opaque-1", title = "입력 검증") => ({ completionToken: token, title, capturedAt: 1, status: "pending" });
const page = (items = [row()], nextCursor?: string) => ({ ok: true, items, nextCursor, retryable: false });
async function mounted(run: (root: HTMLElement, render: (props: Record<string, unknown>) => Promise<void>) => Promise<void>) {
  const { root, restore } = createMilkdownTestDomRoot(); const view = createRoot(root);
  try { await run(root, async props => { flushSync(() => view.render(React.createElement(InboxSurface, props))); await flush(); }); }
  finally { flushSync(() => view.unmount()); await flush(); restore(); }
}

test("Inbox title is escaped and only explicit open resolves its opaque token without completing", async () => {
  await mounted(async (root, render) => {
    const calls: { command: string; args: unknown }[] = []; const opened: string[] = [];
    const title = "제목 <img src=x onerror=alert(1)>";
    await render({ invoke: async (command: string, args: unknown) => {
      calls.push({ command, args }); return command === "get_desktop_inbox"
        ? page([{ ...row("opaque-1", title), body: "hidden source", path: "/hidden/path", documentId: "private-target" }])
        : { ok: true, documentId: "private-target", retryable: false };
    }, onOpenDocument: (id: string) => opened.push(id) });
    assert.equal(root.querySelector("img"), null); assert.ok(root.textContent?.includes(title));
    for (const hidden of ["opaque-1", "hidden source", "/hidden/path", "private-target"]) assert.ok(!root.textContent?.includes(hidden));
    assert.deepEqual(opened, []); const button = root.querySelector<HTMLButtonElement>('[data-action="open-inbox-document"]');
    assert.ok(button); assert.equal(button.type, "button"); button.click(); await flush();
    assert.deepEqual(opened, ["private-target"]);
    assert.deepEqual(calls.map(c => c.command), ["get_desktop_inbox", "resolve_desktop_inbox_document"]);
    assert.deepEqual(calls[1].args, { request: { completionToken: "opaque-1" } });
  });
});

test("duplicate titles retain distinct exact open tokens", async () => {
  await mounted(async (root, render) => {
    const opened: string[] = [];
    await render({ invoke: async (command: string, args: any) => command === "get_desktop_inbox"
      ? page([row("first", "동일 제목"), row("second", "동일 제목")])
      : { ok: true, documentId: args.request.completionToken === "second" ? "doc-second" : "doc-first", retryable: false },
      onOpenDocument: (id: string) => opened.push(id) });
    root.querySelectorAll<HTMLButtonElement>('[data-action="open-inbox-document"]')[1].click(); await flush();
    assert.deepEqual(opened, ["doc-second"]);
  });
});

test("failed or rejected open preserves the list and route with safe feedback", async () => {
  for (const response of [{ ok: false, errorCode: "/private/secret", retryable: false }, new Error("/private/secret")]) {
    await mounted(async (root, render) => {
      const opened: string[] = [];
      await render({ invoke: async (command: string) => {
        if (command === "get_desktop_inbox") return page();
        if (response instanceof Error) throw response; return response;
      }, onOpenDocument: (id: string) => opened.push(id) });
      root.querySelector<HTMLButtonElement>('[data-action="open-inbox-document"]')!.click(); await flush();
      assert.deepEqual(opened, []); assert.ok(root.textContent?.includes("입력 검증"));
      assert.ok(root.textContent?.includes("문서를 열지 못했습니다")); assert.ok(!root.textContent?.includes("/private/secret"));
    });
  }
});

test("a filtered empty page keeps explicit pagination instead of claiming the Inbox is empty", async () => {
  await mounted(async (root, render) => {
    const cursors: unknown[] = [];
    await render({ invoke: async (_: string, args: any) => { cursors.push(args.request.cursor); return cursors.length === 1 ? page([], "opaque-cursor") : page(); } });
    assert.ok(!root.textContent?.includes("새 Inbox 항목이 없습니다."));
    root.querySelector<HTMLButtonElement>('[data-action="load-more-inbox"]')!.click(); await flush();
    assert.deepEqual(cursors, [undefined, "opaque-cursor"]); assert.ok(root.textContent?.includes("입력 검증"));
  });
});

test("completion failures preserve items and show safe feedback without pretending success", async () => {
  await mounted(async (root, render) => {
    let queries = 0;
    await render({ invoke: async (command: string) => { if (command === "get_desktop_inbox") { queries++; return page(); } return { ok: false, errorCode: "private-failure", retryable: true }; } });
    root.querySelector<HTMLButtonElement>('[data-action="complete-inbox-item"]')!.click(); await flush();
    assert.equal(queries, 1); assert.ok(root.textContent?.includes("입력 검증"));
    assert.ok(root.textContent?.includes("완료 처리하지 못했습니다")); assert.ok(!root.textContent?.includes("private-failure"));
  });
});

test("a late open response after an Inbox refresh cannot navigate using a superseded item", async () => {
  await mounted(async (root, render) => {
    let finish!: (value: unknown) => void; const opened: string[] = [];
    const invoke = async (command: string) => command === "get_desktop_inbox" ? page() : new Promise(resolve => { finish = resolve; });
    const props = { invoke, onOpenDocument: (id: string) => opened.push(id) };
    await render({ ...props, refreshRevision: 0 });
    root.querySelector<HTMLButtonElement>('[data-action="open-inbox-document"]')!.click(); await flush();
    await render({ ...props, refreshRevision: 1 });
    finish({ ok: true, documentId: "stale-id", retryable: false }); await flush(); assert.deepEqual(opened, []);
  });
});

test("both root Inbox mounts use the normal document navigation callback and Native registers the read query", async () => {
  const entry = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  const mounts = entry.match(/React\.createElement\(InboxSurface, \{[^}]+\}/g) ?? [];
  assert.equal(mounts.length, 2); assert.ok(mounts.every(value => /onOpenDocument: openDocument/.test(value)));
  const main = await readFile(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
  assert.ok(/fn resolve_desktop_inbox_document/.test(main)); assert.ok(/get_desktop_inbox,\s+resolve_desktop_inbox_document,/.test(main));
});

test("successful completion reloads pending items and a query retry preserves current items on failure", async () => {
  await mounted(async (root, render) => {
    let queries = 0; const commands: string[] = [];
    await render({ invoke: async (command: string) => {
      commands.push(command);
      if (command === "get_desktop_inbox") { queries++; return queries === 1 ? page() : page([]); }
      return { ok: true, retryable: false };
    } });
    root.querySelector<HTMLButtonElement>('[data-action="complete-inbox-item"]')!.click(); await flush();
    assert.deepEqual(commands, ["get_desktop_inbox", "complete_desktop_inbox_item", "get_desktop_inbox"]);
    assert.ok(root.textContent?.includes("새 Inbox 항목이 없습니다."));
  });
  await mounted(async (root, render) => {
    let queries = 0;
    await render({ invoke: async () => { queries++; return queries === 1 ? page([row()], "more") : queries === 2 ? { ok: false } : page(); } });
    root.querySelector<HTMLButtonElement>('[data-action="load-more-inbox"]')!.click(); await flush();
    assert.ok(root.textContent?.includes("입력 검증"));
    root.querySelector<HTMLButtonElement>('[data-action="retry-inbox"]')!.click(); await flush();
    assert.equal(queries, 3); assert.ok(root.textContent?.includes("입력 검증"));
    assert.ok(!root.textContent?.includes("Inbox를 불러올 수 없습니다."));
  });
});
