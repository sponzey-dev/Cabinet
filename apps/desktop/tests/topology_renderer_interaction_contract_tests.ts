import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  validateTopologyRendererCommand,
  validateTopologyRendererEvent,
  type TopologyRendererCommand,
  type TopologyRendererCommandPort,
} from "../src/topology_renderer_port.ts";

test("renderer interaction commands are replaceable by a vendor-independent fake", () => {
  const received: TopologyRendererCommand[] = [];
  const port: TopologyRendererCommandPort = {
    execute(command) {
      validateTopologyRendererCommand(command);
      received.push(command);
    },
  };

  port.execute({ type: "PanBy", delta: { x: 12, y: -4 } });
  port.execute({ type: "ZoomBy", factor: 1.2 });
  port.execute({ type: "FocusNode", key: "opaque-node-key" });
  port.execute({ type: "Fit" });

  assert.deepEqual(received.map((command) => command.type), [
    "PanBy",
    "ZoomBy",
    "FocusNode",
    "Fit",
  ]);
});

test("renderer command validation rejects invalid coordinates, scale, and keys", () => {
  assert.throws(
    () => validateTopologyRendererCommand({ type: "PanBy", delta: { x: Number.NaN, y: 0 } }),
    /TOPOLOGY_RENDERER_DELTA_INVALID/,
  );
  assert.throws(
    () => validateTopologyRendererCommand({ type: "ZoomBy", factor: 0 }),
    /TOPOLOGY_RENDERER_ZOOM_INVALID/,
  );
  assert.throws(
    () => validateTopologyRendererCommand({ type: "FocusNode", key: " " }),
    /TOPOLOGY_RENDERER_NODE_KEY_INVALID/,
  );
});

test("renderer event validation covers hover, drag, context, and background events", () => {
  const events = [
    { type: "NodeHovered", key: "node-a" },
    { type: "NodeHoverCleared", key: "node-a" },
    { type: "NodeDragStarted", key: "node-a", point: { x: 1, y: 2 } },
    { type: "NodeDragCompleted", key: "node-a", point: { x: 3, y: 4 } },
    { type: "NodeContextRequested", key: "node-a", point: { x: 5, y: 6 } },
    { type: "BackgroundActivated", point: { x: 7, y: 8 } },
  ] as const;

  for (const event of events) assert.doesNotThrow(() => validateTopologyRendererEvent(event));
  assert.throws(
    () => validateTopologyRendererEvent({
      type: "NodeContextRequested",
      key: "node-a",
      point: { x: 0, y: Number.POSITIVE_INFINITY },
    }),
    /TOPOLOGY_RENDERER_POINT_INVALID/,
  );
});

test("renderer interaction contract does not import UI or renderer vendors", async () => {
  const source = await readFile(
    new URL("../src/topology_renderer_port.ts", import.meta.url),
    "utf8",
  );
  assert.doesNotMatch(source, /from ["'](?:react|sigma|graphology|@tauri-apps)/);
  assert.doesNotMatch(source, /\b(?:MouseEvent|PointerEvent|HTMLElement)\b/);
});
