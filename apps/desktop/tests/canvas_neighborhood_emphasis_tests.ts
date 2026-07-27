import assert from "node:assert/strict";
import test from "node:test";

import { applyCanvasNeighborhoodEmphasis } from "../src/canvas_neighborhood_emphasis.ts";

class Classes {
  readonly values = new Set<string>();
  toggle(name: string, force: boolean): void {
    if (force) this.values.add(name);
    else this.values.delete(name);
  }
}

function item(attributes: Record<string, string>) {
  return {
    classList: new Classes(),
    getAttribute(name: string) {
      return attributes[name] ?? null;
    },
  };
}

test("Canvas neighborhood emphasis highlights connected cards and edges without changing geometry", () => {
  const one = item({ "data-canvas-node-id": "one" });
  const two = item({ "data-canvas-node-id": "two" });
  const three = item({ "data-canvas-node-id": "three" });
  const connected = item({
    "data-canvas-source-node-id": "one",
    "data-canvas-target-node-id": "two",
  });
  const unrelated = item({
    "data-canvas-source-node-id": "two",
    "data-canvas-target-node-id": "three",
  });
  const host = {
    querySelectorAll(selector: string) {
      return selector === "[data-canvas-node-id]"
        ? [one, two, three]
        : [connected, unrelated];
    },
  };

  applyCanvasNeighborhoodEmphasis(host, "one", true);

  assert.equal(one.classList.values.has("interaction-emphasized"), true);
  assert.equal(two.classList.values.has("interaction-emphasized"), true);
  assert.equal(three.classList.values.has("interaction-muted"), true);
  assert.equal(connected.classList.values.has("interaction-emphasized"), true);
  assert.equal(unrelated.classList.values.has("interaction-muted"), true);

  applyCanvasNeighborhoodEmphasis(host, "one", false);
  assert.deepEqual([...three.classList.values], []);
  assert.deepEqual([...unrelated.classList.values], []);
});
