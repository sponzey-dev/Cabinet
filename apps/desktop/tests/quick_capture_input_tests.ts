import assert from "node:assert/strict";
import test from "node:test";
import React, { act } from "react";
import { QuickCaptureSurface } from "../src/quick_capture_surface.ts";
import { createMilkdownTestDomRoot } from "./support/milkdown_roundtrip_support.ts";

const flush = async (action?: () => void) => {
  await act(async () => { action?.(); await new Promise<void>(resolve => setImmediate(resolve)); });
};
async function mounted(invoke: (command: string, args?: any) => Promise<unknown>, run: (root: HTMLElement) => Promise<void>) {
  const { root, restore } = createMilkdownTestDomRoot();
  // Load ReactDOM after the DOM exists so its actual input event plugin is used.
  const { createRoot } = await import("react-dom/client"); const { flushSync } = await import("react-dom");
  const view = createRoot(root);
  const previousActEnvironment = globalThis.IS_REACT_ACT_ENVIRONMENT;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  try { await flush(() => flushSync(() => view.render(React.createElement(QuickCaptureSurface, { invoke })))); await run(root); }
  finally { await flush(() => view.unmount()); globalThis.IS_REACT_ACT_ENVIRONMENT = previousActEnvironment; restore(); }
}
async function enter(root: HTMLElement, text: string) {
  const input = root.querySelector("textarea")!;
  Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, "value")!.set!.call(input, text);
  await flush(() => input.dispatchEvent(new window.Event("input", { bubbles: true })));
}

test("starting a new draft clears the old saved notice and document-open action", async () => {
  const bodies: string[] = [];
  await mounted(async (command, args) => {
    if (command === "load_desktop_quick_capture_draft") return { present: true, text: "이전 입력", retryable: false };
    if (command === "execute_desktop_quick_capture") bodies.push(args.request.text);
    return { ok: true, retryable: false };
  }, async root => {
    await flush(() => root.querySelector<HTMLButtonElement>(".quick-capture-submit")!.click());
    assert.ok(root.textContent?.includes("저장했습니다.")); assert.ok(root.querySelector(".quick-capture-open"));
    await enter(root, "새 입력");
    assert.equal(root.querySelector("textarea")!.value, "새 입력");
    assert.ok(root.querySelector(".quick-capture-open") === null, "a new draft must hide the previous document-open action");
    assert.ok(!root.textContent?.includes("저장했습니다."));
    await flush(() => root.querySelector<HTMLButtonElement>(".quick-capture-submit")!.click()); assert.deepEqual(bodies, ["이전 입력", "새 입력"]);
  });
});

test("Command+Enter during composition or keyCode 229 does not save; a settled shortcut saves once", async () => {
  let captures = 0;
  await mounted(async command => {
    if (command === "load_desktop_quick_capture_draft") return { present: true, text: "한글 조합 확인", retryable: false };
    if (command === "execute_desktop_quick_capture") captures++;
    return { ok: true, retryable: false };
  }, async root => {
    const input = root.querySelector("textarea")!;
    const composing = new window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "Enter", metaKey: true, isComposing: true });
    await flush(() => input.dispatchEvent(composing)); assert.equal(captures, 0); assert.equal(composing.defaultPrevented, false);
    await flush(() => input.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, key: "Enter", ctrlKey: true, keyCode: 229 })));
    assert.equal(captures, 0);
    await flush(() => {
      input.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, key: "Enter", metaKey: true }));
      input.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, key: "Enter", metaKey: true }));
    }); assert.equal(captures, 1);
  });
});

test("late draft recovery cannot overwrite text already typed by the user", async () => {
  let finish!: (value: unknown) => void; const bodies: string[] = [];
  await mounted(async (command, args) => {
    if (command === "load_desktop_quick_capture_draft") return new Promise(resolve => { finish = resolve; });
    if (command === "execute_desktop_quick_capture") bodies.push(args.request.text);
    return { ok: true, retryable: false };
  }, async root => {
    await enter(root, "현재 사용자 입력");
    await flush(() => finish({ present: true, text: "늦게 도착한 이전 입력", retryable: false }));
    assert.equal(root.querySelector("textarea")!.value, "현재 사용자 입력");
    assert.ok(!root.textContent?.includes("복구했습니다"));
    await flush(() => root.querySelector<HTMLButtonElement>(".quick-capture-submit")!.click()); assert.deepEqual(bodies, ["현재 사용자 입력"]);
  });
});

test("composition start/end guards a shortcut even when its keyboard event omits isComposing", async () => {
  let captures = 0;
  await mounted(async command => {
    if (command === "load_desktop_quick_capture_draft") return { present: true, text: "한글", retryable: false };
    if (command === "execute_desktop_quick_capture") captures++;
    return { ok: true, retryable: false };
  }, async root => {
    const input = root.querySelector("textarea")!;
    await flush(() => input.dispatchEvent(new window.CompositionEvent("compositionstart", { bubbles: true, data: "한" })));
    await flush(() => input.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, key: "Enter", metaKey: true })));
    assert.equal(captures, 0);
    await flush(() => input.dispatchEvent(new window.CompositionEvent("compositionend", { bubbles: true, data: "한글" })));
    await flush(() => input.dispatchEvent(new window.KeyboardEvent("keydown", { bubbles: true, key: "Enter", metaKey: true })));
    assert.equal(captures, 1);
  });
});

test("discard and saved-document-open rejection show safe feedback and keep the current input", async () => {
  let rejecting: "discard" | "open" = "discard";
  await mounted(async command => {
    if (command === "load_desktop_quick_capture_draft") return { present: true, text: "보존할 입력", retryable: false };
    if ((rejecting === "discard" && command === "discard_desktop_quick_capture_draft")
      || (rejecting === "open" && command === "open_desktop_quick_capture_document")) throw new Error("private raw failure");
    return { ok: true, retryable: false };
  }, async root => {
    await flush(() => root.querySelector<HTMLButtonElement>(".quick-capture-discard")!.click());
    assert.equal(root.querySelector("textarea")!.value, "보존할 입력"); assert.ok(root.textContent?.includes("입력을 폐기하지 못했습니다"));
    await flush(() => root.querySelector<HTMLButtonElement>(".quick-capture-submit")!.click()); rejecting = "open";
    await flush(() => root.querySelector<HTMLButtonElement>(".quick-capture-open")!.click());
    assert.ok(root.textContent?.includes("저장한 문서를 열지 못했습니다")); assert.ok(!root.textContent?.includes("private raw failure"));
  });
});
