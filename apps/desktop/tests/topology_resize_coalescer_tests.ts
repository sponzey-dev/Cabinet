import assert from "node:assert/strict";
import test from "node:test";

import { createTopologyResizeCoalescer } from "../src/topology_resize_coalescer.ts";

test("topology resize coalescer applies only the latest resize in one animation frame", () => {
  const callbacks: (() => void)[] = [];
  const resized: string[] = [];
  const coalescer = createTopologyResizeCoalescer({
    requestFrame(callback) {
      callbacks.push(callback);
      return callback;
    },
    cancelFrame() {},
  }, (viewport) => resized.push(`${viewport.width}x${viewport.height}@${viewport.pixelRatio}`));

  coalescer.schedule({ width: 300.2, height: 200.4, pixelRatio: 2 });
  coalescer.schedule({ width: 420.4, height: 260.6, pixelRatio: 2 });

  assert.equal(callbacks.length, 1);
  callbacks.shift()?.();
  assert.deepEqual(resized, ["420x261@2"]);
});

test("topology resize coalescer ignores unchanged and non-positive viewports", () => {
  const callbacks: (() => void)[] = [];
  const resized: string[] = [];
  const coalescer = createTopologyResizeCoalescer({
    requestFrame(callback) {
      callbacks.push(callback);
      return callback;
    },
    cancelFrame() {},
  }, (viewport) => resized.push(`${viewport.width}x${viewport.height}`));

  coalescer.schedule({ width: 300, height: 200, pixelRatio: 1 });
  callbacks.shift()?.();
  coalescer.schedule({ width: 300, height: 200, pixelRatio: 1 });
  coalescer.schedule({ width: 0, height: 200, pixelRatio: 1 });

  assert.deepEqual(resized, ["300x200"]);
  assert.equal(callbacks.length, 0);
});

test("topology resize coalescer cancels a pending resize when disposed", () => {
  let cancelled = false;
  let callback: (() => void) | undefined;
  const coalescer = createTopologyResizeCoalescer({
    requestFrame(next) {
      callback = next;
      return next;
    },
    cancelFrame() {
      cancelled = true;
    },
  }, () => assert.fail("disposed resize must not run"));

  coalescer.schedule({ width: 300, height: 200, pixelRatio: 1 });
  coalescer.dispose();
  callback?.();

  assert.equal(cancelled, true);
});
