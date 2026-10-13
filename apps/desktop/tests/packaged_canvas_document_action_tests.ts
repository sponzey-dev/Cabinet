import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";
import { preparePackagedCanvasDocumentAction } from "../src/packaged_ui_smoke.ts";

test("Canvas smoke selects the exact document and waits for the existing action to become enabled", async () => {
  const window = new Window();
  const previous = new Map<string, PropertyDescriptor | undefined>();
  for (const [name, value] of Object.entries({ HTMLElement: window.HTMLElement, HTMLButtonElement: window.HTMLButtonElement, HTMLSelectElement: window.HTMLSelectElement, Event: window.Event })) {
    previous.set(name, Object.getOwnPropertyDescriptor(globalThis, name));
    Object.defineProperty(globalThis, name, { configurable: true, value });
  }
  try {
    window.document.body.innerHTML = `<select data-action="select-canvas-document-target"><option value="other">Other</option><option value="target">Target</option></select><button data-action="add-canvas-document" disabled>Add</button>`;
    const select = window.document.querySelector("select")!;
    const button = window.document.querySelector("button")!;
    let changed: string | undefined; let delays = 0;
    select.addEventListener("change", () => { changed = select.value; });
    const result = await preparePackagedCanvasDocumentAction(window.document as unknown as Document, "target", async () => {
      if (++delays >= 2) button.disabled = false;
    }, 100);
    assert.equal(changed, "target"); assert.equal(result, button); assert.equal(result.disabled, false);
    select.querySelector('[value="target"]')!.remove();
    await assert.rejects(preparePackagedCanvasDocumentAction(window.document as unknown as Document, "target", async () => {}, 10));
  } finally {
    for (const [name, descriptor] of previous) { if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name); }
    window.happyDOM.abort();
  }
});
