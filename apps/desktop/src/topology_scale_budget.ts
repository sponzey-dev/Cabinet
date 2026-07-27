export const TOPOLOGY_SCALE_NODE_COUNTS = Object.freeze([1_000, 5_000, 10_000] as const);

export interface TopologyScaleProfileResult {
  readonly nodeCount: number;
  readonly edgeCount: number;
  readonly sampleCount: number;
  readonly mappingP50Ms: number;
  readonly mappingP95Ms: number;
  readonly mappingMaxMs: number;
  readonly browserReadyMs: number;
  readonly editorInputDelayMs: number;
  readonly rendererCanvasCount: number;
  readonly browserErrorCount: number;
  readonly unhandledRejectionCount: number;
  readonly routeCycleCount: number;
  readonly resizeSampleCount: number;
  readonly blankStageCount: number;
  readonly positionDriftCountAfterResize: number;
  readonly cameraDriftCountAfterResize: number;
  readonly pendingTimerCountAfterDispose: number;
  readonly activeLayoutCountAfterDispose: number;
  readonly activeRendererCountAfterDispose: number;
  readonly queryP95Ms: number;
  readonly initialLayoutP95Ms: number;
  readonly hoverP95Ms: number;
  readonly panP95Ms: number;
  readonly settingsP95Ms: number;
  readonly resizeMaxTaskMs: number;
  readonly heapSampleCount: number;
  readonly peakHeapDeltaBytes: number;
  readonly retainedHeapDeltaBytesAfterDispose: number;
}

export interface TopologyScaleReport {
  readonly marker: "topology_scale_budget=passed";
  readonly sourceFingerprint: string;
  readonly appFingerprint: string;
  readonly runtime: "packaged_macos_webview";
  readonly collectionMode: "measured";
  readonly diagnostics: "sanitized";
  readonly profiles: readonly TopologyScaleProfileResult[];
}

export interface TopologyScaleValidation {
  readonly passed: boolean;
  readonly findingIds: readonly string[];
}

const MAPPING_P95_BUDGET_MS = 300;
const BROWSER_READY_BUDGET_MS = 3_000;
const EDITOR_INPUT_DELAY_BUDGET_MS = 100;
const REQUIRED_SAMPLE_COUNT = 30;
const REQUIRED_ROUTE_CYCLE_COUNT = 20;
const REQUIRED_RESIZE_SAMPLE_COUNT = 20;
const QUERY_P95_BUDGET_MS = 300;
const INITIAL_LAYOUT_P95_BUDGET_MS = 3_000;
const INTERACTION_P95_BUDGET_MS = 50;
const RESIZE_MAX_TASK_BUDGET_MS = 50;
const REQUIRED_HEAP_SAMPLE_COUNT = 20;
const PEAK_HEAP_DELTA_BUDGET_BYTES = 128 * 1024 * 1024;
const RETAINED_HEAP_DELTA_BUDGET_BYTES = 32 * 1024 * 1024;

export function validateTopologyScaleReport(
  report: TopologyScaleReport,
  expectedSourceFingerprint?: string,
  expectedAppFingerprint?: string,
): TopologyScaleValidation {
  const findings: string[] = [];
  if (report?.marker !== "topology_scale_budget=passed") findings.push("marker");
  if (!validFingerprint(report?.sourceFingerprint)) findings.push("source_fingerprint");
  if (!validFingerprint(report?.appFingerprint)) findings.push("app_fingerprint");
  if (report?.runtime !== "packaged_macos_webview") findings.push("runtime");
  if (report?.collectionMode !== "measured") findings.push("collection_mode");
  if (expectedSourceFingerprint && report.sourceFingerprint !== expectedSourceFingerprint) findings.push("stale_source_fingerprint");
  if (expectedAppFingerprint && report.appFingerprint !== expectedAppFingerprint) findings.push("stale_app_fingerprint");
  if (containsSensitiveData(JSON.stringify(report ?? {}))) findings.push("sensitive_data");
  const profiles = Array.isArray(report?.profiles) ? report.profiles : [];
  for (const nodeCount of TOPOLOGY_SCALE_NODE_COUNTS) {
    const profile = profiles.find((candidate) => candidate.nodeCount === nodeCount);
    const suffix = `${nodeCount}`;
    if (!profile) {
      findings.push(`profile_${suffix}`);
      continue;
    }
    if (profile.edgeCount !== nodeCount * 2) findings.push(`edge_count_${suffix}`);
    if (profile.sampleCount < REQUIRED_SAMPLE_COUNT) findings.push(`sample_count_${suffix}`);
    if (!isBounded(profile.mappingP50Ms, 0, profile.mappingP95Ms)) findings.push(`mapping_p50_${suffix}`);
    if (!isBounded(profile.mappingP95Ms, profile.mappingP50Ms, MAPPING_P95_BUDGET_MS)) findings.push(`mapping_p95_${suffix}`);
    if (!isBounded(profile.mappingMaxMs, profile.mappingP95Ms, Number.MAX_SAFE_INTEGER)) findings.push(`mapping_max_${suffix}`);
    if (!isBounded(profile.browserReadyMs, 0, BROWSER_READY_BUDGET_MS)) findings.push(`browser_ready_${suffix}`);
    if (!isBounded(profile.editorInputDelayMs, 0, EDITOR_INPUT_DELAY_BUDGET_MS)) findings.push(`editor_input_delay_${suffix}`);
    if (!(profile.rendererCanvasCount >= 1)) findings.push(`renderer_canvas_${suffix}`);
    if (profile.browserErrorCount !== 0) findings.push(`browser_error_${suffix}`);
    if (profile.unhandledRejectionCount !== 0) findings.push(`unhandled_rejection_${suffix}`);
    if (!isIntegerAtLeast(profile.routeCycleCount, REQUIRED_ROUTE_CYCLE_COUNT)) findings.push(`route_cycle_count_${suffix}`);
    if (!isIntegerAtLeast(profile.resizeSampleCount, REQUIRED_RESIZE_SAMPLE_COUNT)) findings.push(`resize_sample_count_${suffix}`);
    if (!isZeroInteger(profile.blankStageCount)) findings.push(`blank_stage_${suffix}`);
    if (!isZeroInteger(profile.positionDriftCountAfterResize)) findings.push(`position_drift_after_resize_${suffix}`);
    if (!isZeroInteger(profile.cameraDriftCountAfterResize)) findings.push(`camera_drift_after_resize_${suffix}`);
    if (!isZeroInteger(profile.pendingTimerCountAfterDispose)) findings.push(`pending_timer_after_dispose_${suffix}`);
    if (!isZeroInteger(profile.activeLayoutCountAfterDispose)) findings.push(`active_layout_after_dispose_${suffix}`);
    if (!isZeroInteger(profile.activeRendererCountAfterDispose)) findings.push(`active_renderer_after_dispose_${suffix}`);
    if (!isBounded(profile.queryP95Ms, 0, QUERY_P95_BUDGET_MS)) findings.push(`query_p95_${suffix}`);
    if (!isBounded(profile.initialLayoutP95Ms, 0, INITIAL_LAYOUT_P95_BUDGET_MS)) findings.push(`initial_layout_p95_${suffix}`);
    if (!isBounded(profile.hoverP95Ms, 0, INTERACTION_P95_BUDGET_MS)) findings.push(`hover_p95_${suffix}`);
    if (!isBounded(profile.panP95Ms, 0, INTERACTION_P95_BUDGET_MS)) findings.push(`pan_p95_${suffix}`);
    if (!isBounded(profile.settingsP95Ms, 0, INTERACTION_P95_BUDGET_MS)) findings.push(`settings_p95_${suffix}`);
    if (!isBounded(profile.resizeMaxTaskMs, 0, RESIZE_MAX_TASK_BUDGET_MS)) findings.push(`resize_max_task_${suffix}`);
    if (!isIntegerAtLeast(profile.heapSampleCount, REQUIRED_HEAP_SAMPLE_COUNT)) findings.push(`heap_sample_count_${suffix}`);
    if (!isBounded(profile.peakHeapDeltaBytes, 0, PEAK_HEAP_DELTA_BUDGET_BYTES)) findings.push(`peak_heap_delta_${suffix}`);
    if (!isBounded(profile.retainedHeapDeltaBytesAfterDispose, 0, RETAINED_HEAP_DELTA_BUDGET_BYTES)) {
      findings.push(`retained_heap_after_dispose_${suffix}`);
    }
  }
  if (profiles.some((profile) => !TOPOLOGY_SCALE_NODE_COUNTS.includes(profile.nodeCount as 1000 | 5000 | 10000))) {
    findings.push("unknown_profile");
  }
  return Object.freeze({ passed: findings.length === 0, findingIds: Object.freeze(findings) });
}

export function nearestRankPercentile(samples: readonly number[], percentile: number): number {
  if (samples.length === 0) return 0;
  if (!Number.isFinite(percentile) || percentile <= 0 || percentile > 1) throw new Error("TOPOLOGY_PERCENTILE_INVALID");
  const sorted = [...samples].sort((left, right) => left - right);
  return sorted[Math.ceil(sorted.length * percentile) - 1] ?? 0;
}

function isBounded(value: number, minimum: number, maximum: number): boolean {
  return Number.isFinite(value) && value >= minimum && value <= maximum;
}

function isIntegerAtLeast(value: number, minimum: number): boolean {
  return Number.isInteger(value) && value >= minimum;
}

function isZeroInteger(value: number): boolean {
  return Number.isInteger(value) && value === 0;
}

function validFingerprint(value: string | undefined): boolean {
  return /^[a-f0-9]{64}$/.test(value ?? "");
}

function containsSensitiveData(value: string): boolean {
  return ["/Users/", "C:\\Users\\", "notes/", ".md", "document body", "provider_api_key", "sessionToken"].some((token) => value.includes(token));
}
