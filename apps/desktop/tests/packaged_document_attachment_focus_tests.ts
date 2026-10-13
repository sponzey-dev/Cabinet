import assert from "node:assert/strict";
import test from "node:test";
import { Window } from "happy-dom";
import { runDocumentAttachmentWorkflow } from "../src/packaged_ui_smoke.ts";

const actions = ["select-document-asset", "open-document-asset-externally", "unlink-document-asset", "cancel-document-asset-unlink"] as const;

for (const action of actions) {
for (const scenario of ["late", "never", "disabled"] as const) {
  test(`document attachment workflow ${action} ${scenario} focus keeps keyboard activation guarded`, async () => {
    const window = new Window();
    const saved = new Map<string, PropertyDescriptor | undefined>();
    for (const name of ["HTMLElement", "HTMLButtonElement", "Event", "KeyboardEvent"]) {
      saved.set(name, Object.getOwnPropertyDescriptor(globalThis, name));
      Object.defineProperty(globalThis, name, { value: window[name], configurable: true });
    }
    try {
      const document = window.document;
      document.body.innerHTML = `
        <button data-action="open-linked-document" data-linked-document-id="doc-1">Open</button>
        <section data-cabinet-authoring-state="Saved" data-document-id="doc-1"></section>
        <section data-document-inspector-tab="attachments">
          <button data-action="select-document-asset">Asset</button>
          <button data-action="open-document-asset-externally">External</button>
          <button data-action="unlink-document-asset">Unlink</button>
          <button data-action="cancel-document-asset-unlink">Cancel</button>
        </section>`;
      let focused: Element | null = null;
      let attempts = 0;
      const activations: string[] = [];
      for (const button of document.querySelectorAll<HTMLButtonElement>("button")) {
        button.focus = () => {
          if (button.dataset.action !== action) focused = button;
          else if (scenario === "late" && ++attempts >= 3) focused = button;
        };
        button.addEventListener("keydown", () => {
          assert.equal(focused, button, "keyboard event requires actual focus");
          activations.push(button.dataset.action!);
        });
      }
      const selected = document.querySelector<HTMLButtonElement>(`[data-action="${action}"]`)!;
      selected.disabled = scenario === "disabled";
      document.querySelector('[data-action="open-document-asset-externally"]')!.addEventListener("click", () => {
        document.body.insertAdjacentHTML("beforeend", '<div data-document-asset-open-state="Opened"></div>');
      });
      document.querySelector('[data-action="unlink-document-asset"]')!.addEventListener("click", () => {
        document.body.insertAdjacentHTML("beforeend", '<div data-document-asset-unlink-state="Confirming"></div>');
      });
      document.querySelector('[data-action="cancel-document-asset-unlink"]')!.addEventListener("click", () => {
        document.querySelector('[data-document-asset-unlink-state]')?.remove();
      });
      const smokeDocument = {
        querySelector(selector: string) {
          return selector === ":focus" ? focused : document.querySelector(selector);
        },
      };
      const run = () => runDocumentAttachmentWorkflow(smokeDocument, "doc-1", async () => {}, 20, () => {});
      if (scenario === "late") {
        const result = await run();
        assert.deepEqual(activations, actions);
        assert.ok(attempts >= 3);
        assert.deepEqual(result, { actionCount: 8, durableReadbackCount: 2 });
      } else {
        await assert.rejects(run, /PACKAGED_UI_(?:FOCUS_FAILED|MARKER_TIMEOUT)/);
        assert.deepEqual(activations, actions.slice(0, actions.indexOf(action)));
      }
    } finally {
      for (const [name, descriptor] of saved) {
        if (descriptor) Object.defineProperty(globalThis, name, descriptor);
        else Reflect.deleteProperty(globalThis, name);
      }
      window.happyDOM.abort();
    }
  });
}
}
