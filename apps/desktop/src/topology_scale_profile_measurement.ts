import type { TopologyLifecycleEvidence } from "./topology_lifecycle_probe.ts";
import {
  nearestRankPercentile,
  type TopologyScaleProfileResult,
} from "./topology_scale_budget.ts";

type MeasuredOperation = () => void | Promise<void>;
type LifecycleResult = Omit<TopologyLifecycleEvidence, "nodeCount">;

export interface TopologyScaleMeasurementOptions {
  readonly nodeCount: number;
  readonly edgeCount: number;
  readonly sampleCount: number;
  readonly clock: { nowMs(): number };
  readonly heap: { usedBytes(): number | Promise<number> };
  readonly operations: Readonly<{
    mapping: MeasuredOperation;
    query: MeasuredOperation;
    initialLayout: MeasuredOperation;
    hover: MeasuredOperation;
    pan: MeasuredOperation;
    settings: MeasuredOperation;
    resize: MeasuredOperation;
    browserReady: MeasuredOperation;
    editorInput: MeasuredOperation;
    dispose(): void | Promise<void>;
  }>;
  readonly observations: Readonly<{
    rendererCanvasCount(): number;
    browserErrorCount(): number;
    unhandledRejectionCount(): number;
  }>;
  readonly lifecycle: LifecycleResult;
}

export async function measureTopologyScaleProfile(
  options: TopologyScaleMeasurementOptions,
): Promise<TopologyScaleProfileResult> {
  validateOptions(options);
  let baselineHeap: number | undefined;
  const heapSamples: number[] = [];
  let observations: Readonly<{ canvas: number; errors: number; rejections: number }> | undefined;
  let metrics: Readonly<Record<string, readonly number[]>> | undefined;
  let failed = false;
  let failureCode = "TOPOLOGY_SCALE_MEASUREMENT_FAILED";
  try {
    baselineHeap = await readHeap(options);
    heapSamples.push(baselineHeap);
    metrics = Object.freeze({
      mapping: await sampleStage("MAPPING", options.operations.mapping, options, heapSamples),
      query: await sampleStage("QUERY", options.operations.query, options, heapSamples),
      initialLayout: await sampleStage("INITIAL_LAYOUT", options.operations.initialLayout, options, heapSamples),
      hover: await sampleStage("HOVER", options.operations.hover, options, heapSamples),
      pan: await sampleStage("PAN", options.operations.pan, options, heapSamples),
      settings: await sampleStage("SETTINGS", options.operations.settings, options, heapSamples),
      resize: await sampleStage("RESIZE", options.operations.resize, options, heapSamples),
      browserReady: await sampleStage("BROWSER_READY", options.operations.browserReady, options, heapSamples),
      editorInput: await sampleStage("EDITOR_INPUT", options.operations.editorInput, options, heapSamples),
    });
    observations = Object.freeze({
      canvas: readCount(options.observations.rendererCanvasCount()),
      errors: readCount(options.observations.browserErrorCount()),
      rejections: readCount(options.observations.unhandledRejectionCount()),
    });
  } catch (error) {
    failed = true;
    if (error instanceof Error && /^TOPOLOGY_(?:SCALE|RENDERER)_[A-Z0-9_]+$/.test(error.message)) {
      failureCode = error.message;
    }
  }
  try {
    await options.operations.dispose();
  } catch {
    failed = true;
  }
  const disposedHeap = await readHeapSafely(options);
  if (disposedHeap === undefined) failed = true;
  else heapSamples.push(disposedHeap);
  if (failed || baselineHeap === undefined || !metrics || !observations || disposedHeap === undefined) {
    throw new Error(failureCode);
  }
  const mapping = metrics.mapping;
  const peakHeap = Math.max(...heapSamples);
  const lifecycle = options.lifecycle;
  return Object.freeze({
    nodeCount: options.nodeCount,
    edgeCount: options.edgeCount,
    sampleCount: options.sampleCount,
    mappingP50Ms: nearestRankPercentile(mapping, 0.5),
    mappingP95Ms: nearestRankPercentile(mapping, 0.95),
    mappingMaxMs: Math.max(...mapping),
    browserReadyMs: nearestRankPercentile(metrics.browserReady, 0.95),
    editorInputDelayMs: nearestRankPercentile(metrics.editorInput, 0.95),
    rendererCanvasCount: observations.canvas,
    browserErrorCount: observations.errors,
    unhandledRejectionCount: observations.rejections,
    routeCycleCount: lifecycle.routeCycleCount,
    resizeSampleCount: lifecycle.resizeSampleCount,
    blankStageCount: lifecycle.blankStageCount,
    positionDriftCountAfterResize: lifecycle.positionDriftCountAfterResize,
    cameraDriftCountAfterResize: lifecycle.cameraDriftCountAfterResize,
    pendingTimerCountAfterDispose: lifecycle.pendingTimerCountAfterDispose,
    activeLayoutCountAfterDispose: lifecycle.activeLayoutCountAfterDispose,
    activeRendererCountAfterDispose: lifecycle.activeRendererCountAfterDispose,
    queryP95Ms: nearestRankPercentile(metrics.query, 0.95),
    initialLayoutP95Ms: nearestRankPercentile(metrics.initialLayout, 0.95),
    hoverP95Ms: nearestRankPercentile(metrics.hover, 0.95),
    panP95Ms: nearestRankPercentile(metrics.pan, 0.95),
    settingsP95Ms: nearestRankPercentile(metrics.settings, 0.95),
    resizeMaxTaskMs: Math.max(...metrics.resize),
    heapSampleCount: heapSamples.length,
    peakHeapDeltaBytes: Math.max(0, peakHeap - baselineHeap),
    retainedHeapDeltaBytesAfterDispose: Math.max(0, disposedHeap - baselineHeap),
  });
}

async function sampleStage(
  stage: string,
  operation: MeasuredOperation,
  options: TopologyScaleMeasurementOptions,
  heapSamples: number[],
): Promise<readonly number[]> {
  try {
    return await sample(operation, options, heapSamples);
  } catch (error) {
    if (error instanceof Error && /^TOPOLOGY_RENDERER_[A-Z0-9_]+$/.test(error.message)) {
      throw error;
    }
    throw new Error(`TOPOLOGY_SCALE_MEASUREMENT_${stage}_FAILED`);
  }
}

async function sample(
  operation: MeasuredOperation,
  options: TopologyScaleMeasurementOptions,
  heapSamples: number[],
): Promise<readonly number[]> {
  const samples: number[] = [];
  for (let index = 0; index < options.sampleCount; index += 1) {
    const started = readClock(options);
    await operation();
    const elapsed = readClock(options) - started;
    if (!Number.isFinite(elapsed) || elapsed < 0) throw new Error("TOPOLOGY_SCALE_CLOCK_INVALID");
    samples.push(elapsed);
    heapSamples.push(await readHeap(options));
  }
  return Object.freeze(samples);
}

function validateOptions(options: TopologyScaleMeasurementOptions): void {
  if (!Number.isInteger(options.nodeCount) || options.nodeCount <= 0
    || !Number.isInteger(options.edgeCount) || options.edgeCount < 0
    || !Number.isInteger(options.sampleCount) || options.sampleCount < 30) {
    throw new Error("TOPOLOGY_SCALE_MEASUREMENT_INPUT_INVALID");
  }
}

function readClock(options: TopologyScaleMeasurementOptions): number {
  const value = options.clock.nowMs();
  if (!Number.isFinite(value)) throw new Error("TOPOLOGY_SCALE_CLOCK_INVALID");
  return value;
}

async function readHeap(options: TopologyScaleMeasurementOptions): Promise<number> {
  const value = await options.heap.usedBytes();
  if (!Number.isFinite(value) || value < 0) throw new Error("TOPOLOGY_SCALE_HEAP_INVALID");
  return value;
}

async function readHeapSafely(
  options: TopologyScaleMeasurementOptions,
): Promise<number | undefined> {
  try {
    return await readHeap(options);
  } catch {
    return undefined;
  }
}

function readCount(value: number): number {
  if (!Number.isInteger(value) || value < 0) throw new Error("TOPOLOGY_SCALE_OBSERVATION_INVALID");
  return value;
}
