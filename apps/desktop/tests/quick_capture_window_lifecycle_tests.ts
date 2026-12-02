import assert from "node:assert/strict";
import test from "node:test";
import React, { act } from "react";
import { readFile } from "node:fs/promises";
import { QuickCaptureSurface } from "../src/quick_capture_surface.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

const flush = async (action?: () => void) => { await act(async () => { action?.(); await new Promise<void>(resolve => setImmediate(resolve)); }); };
async function mounted(invoke: (command: string, args?: any) => Promise<unknown>, run: (root: HTMLElement) => Promise<void>) {
  const { root, restore } = createMilkdownTestDomRoot();
  const { createRoot } = await import("react-dom/client"); const view = createRoot(root);
  const previous = globalThis.IS_REACT_ACT_ENVIRONMENT; globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  try { await flush(() => view.render(React.createElement(QuickCaptureSurface, { invoke }))); await run(root); }
  finally { await flush(() => view.unmount()); globalThis.IS_REACT_ACT_ENVIRONMENT = previous; restore(); }
}
const draft = { present: true, text: "입력 재검증\n한글 조합 재확인", retryable: false };
const ok = { ok: true, retryable: false };
async function keySave(root: HTMLElement) {
  await flush(() => root.querySelector("textarea")!.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "Enter", metaKey: true })));
}
async function enter(root: HTMLElement, value: string) {
  const input = root.querySelector("textarea")!;
  Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, "value")!.set!.call(input, value);
  await flush(() => input.dispatchEvent(new window.Event("input", { bubbles: true })));
}

test("Command+Enter waits for durable success before hiding and does not open another window", async () => {
  const commands: string[] = []; let finish!: (value: unknown) => void;
  await mounted(async command => {
    commands.push(command); if (command === "load_desktop_quick_capture_draft") return draft;
    if (command === "execute_desktop_quick_capture") return new Promise(resolve => { finish = resolve; });
    return ok;
  }, async root => {
    await keySave(root); assert.ok(!commands.includes("dismiss_desktop_quick_capture_window"));
    assert.equal(root.querySelector("textarea")!.value, draft.text);
    await flush(() => finish(ok));
    assert.deepEqual(commands, ["load_desktop_quick_capture_draft", "execute_desktop_quick_capture", "dismiss_desktop_quick_capture_window"]);
    assert.ok(root.querySelector('[data-quick-capture-window-state="hidden"]'));
    assert.equal(root.querySelector("textarea")!.value, "");
    await keySave(root); assert.equal(commands.filter(c => c === "execute_desktop_quick_capture").length, 1);
  });
});

test("failed saves keep the exact input and never request a hide", async () => {
  for (const outcome of [{ ok: false, errorCode: "QUICK_CAPTURE_RECOVERY_REQUIRED", retryable: true }, new Error("private raw failure")]) {
    const commands: string[] = [];
    await mounted(async command => {
      commands.push(command); if (command === "load_desktop_quick_capture_draft") return draft;
      if (outcome instanceof Error) throw outcome; return outcome;
    }, async root => {
      await keySave(root); assert.equal(root.querySelector("textarea")!.value, draft.text);
      assert.ok(!commands.includes("dismiss_desktop_quick_capture_window")); assert.ok(!root.textContent?.includes("private raw failure"));
    });
  }
});

test("hide failure reports an already saved document and retries only hide without creating another capture", async () => {
  let captures = 0; let hides = 0;
  await mounted(async command => {
    if (command === "load_desktop_quick_capture_draft") return draft;
    if (command === "execute_desktop_quick_capture") captures++;
    if (command === "dismiss_desktop_quick_capture_window" && ++hides === 1) return { ok: false, retryable: true };
    return ok;
  }, async root => {
    await keySave(root); assert.equal(captures, 1); assert.equal(hides, 1);
    assert.ok(root.textContent?.includes("저장은 완료했습니다")); assert.equal(root.querySelector("textarea")!.value, "");
    await keySave(root); assert.equal(captures, 1);
    const retry = root.querySelector<HTMLButtonElement>('[data-action="retry-quick-capture-dismiss"]'); assert.ok(retry);
    await flush(() => retry.click()); assert.equal(captures, 1); assert.equal(hides, 2);
    assert.ok(root.querySelector('[data-quick-capture-window-state="hidden"]'));
  });
});

test("reopening the retained window clears saved state, focuses a fresh editor and saves only new text", async () => {
  const bodies: string[] = [];
  await mounted(async (command, args) => {
    if (command === "load_desktop_quick_capture_draft") return draft;
    if (command === "execute_desktop_quick_capture") bodies.push(args.request.text); return ok;
  }, async root => {
    await keySave(root);
    await flush(() => window.dispatchEvent(new window.Event("focus")));
    assert.ok(!root.textContent?.includes("저장했습니다."));
    assert.ok(document.activeElement === root.querySelector("textarea"), "reopened window needs editor focus");
    await enter(root, "두 번째 입력"); await keySave(root); assert.deepEqual(bodies, [draft.text, "두 번째 입력"]);
  });
});

test("Native registers a caller-scoped hide command without showing or constructing a window", async () => {
  const source = await readFile(new URL("../src-tauri/src/main.rs", import.meta.url), "utf8");
  const start = source.indexOf("fn dismiss_desktop_quick_capture_window(");
  assert.ok(start >= 0); const command = source.slice(start, source.indexOf("#[tauri::command]", start + 5));
  assert.ok(command.includes("window: tauri::WebviewWindow")); assert.ok(command.includes("dismiss_quick_capture_window"));
  assert.ok(!/request_quick_capture_window|WebviewWindowBuilder|\.show\(/.test(command));
  assert.ok(/discard_desktop_quick_capture_draft,\s+dismiss_desktop_quick_capture_window,/.test(source));
});
