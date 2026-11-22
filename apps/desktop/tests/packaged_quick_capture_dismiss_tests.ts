import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";
import { Window } from "happy-dom";
import { runPackagedQuickCaptureWindowSmoke } from "../src/packaged_ui_smoke.ts";

for (const result of ["hidden", "visible"] as const) {
  test(`packaged capture requires saved and hidden readback (${result}) without reopening a window`, async () => {
    const browser = new Window(); const previous = new Map<string, PropertyDescriptor | undefined>();
    for (const name of ["HTMLTextAreaElement", "Event", "KeyboardEvent"]) {
      previous.set(name, Object.getOwnPropertyDescriptor(globalThis, name));
      Object.defineProperty(globalThis, name, { value: browser[name], configurable: true });
    }
    const commands: string[] = []; let shortcuts = 0;
    browser.document.body.innerHTML = '<main class="quick-capture-surface"><textarea id="quick-capture-text"></textarea></main>';
    browser.document.querySelector("textarea")!.addEventListener("keydown", event => {
      if ((event as KeyboardEvent).metaKey && (event as KeyboardEvent).key === "Enter") {
        shortcuts++; const surface = browser.document.querySelector("main")!;
        surface.setAttribute("data-quick-capture-state", result === "hidden" ? "saved" : "dismiss_failed");
        surface.setAttribute("data-quick-capture-window-state", result);
      }
    });
    try {
      const state = await runPackagedQuickCaptureWindowSmoke({ document: browser.document,
        invoke: async command => { commands.push(command); return { enabled: true, stage: "initial" }; },
        delay: async () => {}, markerTimeoutMs: 20 });
      assert.equal(shortcuts, 1); assert.equal(state, result === "hidden" ? "Passed" : "Failed");
      assert.deepEqual(commands, ["get_packaged_ui_smoke_mode"]);
    } finally {
      for (const [name, descriptor] of previous) {
        if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name);
      }
      browser.happyDOM.abort();
    }
  });
}

test("main packaged workflow opens and completes distinct Inbox actions after capture dismissal", async () => {
  const source = await readFile(new URL("../src/packaged_ui_smoke.ts", import.meta.url), "utf8");
  const start = source.indexOf("async function runQuickCaptureInboxWorkflow("); const end = source.indexOf("async function waitForInboxEmpty", start);
  const flow = source.slice(start, end);
  assert.ok(flow.includes('[data-action="open-inbox-document"]'));
  assert.ok(flow.includes('[data-action="complete-inbox-item"]'));
  assert.ok(flow.indexOf('setFailureStage("quickCaptureInboxPending")') < flow.indexOf('setFailureStage("quickCaptureHandoff")'));
  assert.ok(!flow.includes('".inbox-summary li button"'));
});
