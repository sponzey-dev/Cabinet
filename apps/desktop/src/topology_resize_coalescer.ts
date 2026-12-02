import type { TopologyRendererViewport } from "./topology_renderer_port.ts";

export interface TopologyResizeFrameScheduler {
  requestFrame(callback: () => void): unknown;
  cancelFrame(handle: unknown): void;
}

export interface TopologyResizeCoalescer {
  schedule(viewport: TopologyRendererViewport): void;
  dispose(): void;
}

export function createTopologyResizeCoalescer(
  scheduler: TopologyResizeFrameScheduler,
  onResize: (viewport: TopologyRendererViewport) => void,
): TopologyResizeCoalescer {
  let pending: TopologyRendererViewport | undefined;
  let frame: unknown;
  let previousKey: string | undefined;

  return {
    schedule(viewport) {
      const normalized = normalizeViewport(viewport);
      if (!normalized) return;
      if (!frame && viewportKey(normalized) === previousKey) return;
      pending = normalized;
      if (frame) return;
      frame = scheduler.requestFrame(() => {
        frame = undefined;
        const next = pending;
        pending = undefined;
        if (!next || viewportKey(next) === previousKey) return;
        previousKey = viewportKey(next);
        onResize(next);
      });
    },
    dispose() {
      if (frame) scheduler.cancelFrame(frame);
      frame = undefined;
      pending = undefined;
    },
  };
}

function normalizeViewport(viewport: TopologyRendererViewport): TopologyRendererViewport | undefined {
  if (![viewport.width, viewport.height, viewport.pixelRatio].every(Number.isFinite)) return undefined;
  const width = Math.round(viewport.width);
  const height = Math.round(viewport.height);
  const pixelRatio = Math.max(1, Math.round(viewport.pixelRatio * 100) / 100);
  if (width <= 0 || height <= 0) return undefined;
  return Object.freeze({ width, height, pixelRatio });
}

function viewportKey(viewport: TopologyRendererViewport): string {
  return `${viewport.width}x${viewport.height}@${viewport.pixelRatio}`;
}
