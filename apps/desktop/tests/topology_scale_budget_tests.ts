import assert from "node:assert/strict";
import test from "node:test";

import {
  nearestRankPercentile,
  validateTopologyScaleReport,
  type TopologyScaleReport,
} from "../src/topology_scale_budget.ts";

const fingerprint = "a".repeat(64);
const appFingerprint = "b".repeat(64);

test("topology scale report requires complete sanitized 1k 5k and 10k evidence", () => {
  assert.deepEqual(validateTopologyScaleReport(validReport(), fingerprint, appFingerprint), { passed: true, findingIds: [] });
  const missing = validReport();
  missing.profiles = missing.profiles.filter((profile) => profile.nodeCount !== 5_000);
  assert.ok(validateTopologyScaleReport(missing, fingerprint).findingIds.includes("profile_5000"));
});

test("topology scale report rejects simulated runtime and stale app artifact", () => {
  const report = validReport();
  (report as MutableReport & { runtime: string }).runtime = "in_process";
  (report as MutableReport & { collectionMode: string }).collectionMode = "simulated";
  report.appFingerprint = "c".repeat(64);
  const findings = validateTopologyScaleReport(report, fingerprint, appFingerprint).findingIds;
  assert.ok(findings.includes("runtime"));
  assert.ok(findings.includes("collection_mode"));
  assert.ok(findings.includes("stale_app_fingerprint"));
});

test("topology scale report fails closed without route resize and disposal evidence", () => {
  const report = validReport();
  delete (report.profiles[0] as { routeCycleCount?: number }).routeCycleCount;
  report.profiles[0].resizeSampleCount = 19;
  report.profiles[1].blankStageCount = 1;
  report.profiles[1].positionDriftCountAfterResize = 1;
  report.profiles[1].cameraDriftCountAfterResize = 1;
  report.profiles[2].pendingTimerCountAfterDispose = 1;
  report.profiles[2].activeLayoutCountAfterDispose = 1;
  report.profiles[2].activeRendererCountAfterDispose = 1;

  const findings = validateTopologyScaleReport(report, fingerprint).findingIds;
  for (const finding of [
    "route_cycle_count_1000",
    "resize_sample_count_1000",
    "blank_stage_5000",
    "position_drift_after_resize_5000",
    "camera_drift_after_resize_5000",
    "pending_timer_after_dispose_10000",
    "active_layout_after_dispose_10000",
    "active_renderer_after_dispose_10000",
  ]) {
    assert.ok(findings.includes(finding), finding);
  }
});

test("topology scale report fails closed on missing performance and retained memory evidence", () => {
  const report = validReport();
  delete (report.profiles[0] as { queryP95Ms?: number }).queryP95Ms;
  report.profiles[0].initialLayoutP95Ms = 3_001;
  report.profiles[1].hoverP95Ms = 51;
  report.profiles[1].panP95Ms = 51;
  report.profiles[1].settingsP95Ms = 51;
  report.profiles[2].resizeMaxTaskMs = 51;
  report.profiles[2].heapSampleCount = 19;
  report.profiles[2].peakHeapDeltaBytes = (128 * 1024 * 1024) + 1;
  report.profiles[2].retainedHeapDeltaBytesAfterDispose = (32 * 1024 * 1024) + 1;

  const findings = validateTopologyScaleReport(report, fingerprint).findingIds;
  for (const finding of [
    "query_p95_1000",
    "initial_layout_p95_1000",
    "hover_p95_5000",
    "pan_p95_5000",
    "settings_p95_5000",
    "resize_max_task_10000",
    "heap_sample_count_10000",
    "peak_heap_delta_10000",
    "retained_heap_after_dispose_10000",
  ]) {
    assert.ok(findings.includes(finding), finding);
  }
});

test("topology scale report fails closed on budget resource and sensitive evidence", () => {
  const report = validReport();
  report.sourceFingerprint = "b".repeat(64);
  report.profiles[2].mappingP95Ms = 301;
  report.profiles[2].editorInputDelayMs = 101;
  report.profiles[2].browserErrorCount = 1;
  report.diagnostics = "/Users/private/notes/source.md" as "sanitized";
  const findings = validateTopologyScaleReport(report, fingerprint).findingIds;
  for (const finding of ["stale_source_fingerprint", "mapping_p95_10000", "editor_input_delay_10000", "browser_error_10000", "sensitive_data"]) {
    assert.ok(findings.includes(finding), finding);
  }
});

test("nearest-rank percentile is deterministic and rejects invalid input", () => {
  assert.equal(nearestRankPercentile([5, 1, 3, 2, 4], 0.5), 3);
  assert.equal(nearestRankPercentile([5, 1, 3, 2, 4], 0.95), 5);
  assert.equal(nearestRankPercentile([], 0.95), 0);
  assert.throws(() => nearestRankPercentile([1], 0), /TOPOLOGY_PERCENTILE_INVALID/);
});

function validReport(): MutableReport {
  return {
    marker: "topology_scale_budget=passed",
    sourceFingerprint: fingerprint,
    appFingerprint,
    runtime: "packaged_macos_webview",
    collectionMode: "measured",
    diagnostics: "sanitized",
    profiles: [1_000, 5_000, 10_000].map((nodeCount) => ({
      nodeCount,
      edgeCount: nodeCount * 2,
      sampleCount: 30,
      mappingP50Ms: 10,
      mappingP95Ms: 20,
      mappingMaxMs: 30,
      browserReadyMs: 800,
      editorInputDelayMs: 20,
      rendererCanvasCount: 7,
      browserErrorCount: 0,
      unhandledRejectionCount: 0,
      routeCycleCount: 20,
      resizeSampleCount: 20,
      blankStageCount: 0,
      positionDriftCountAfterResize: 0,
      cameraDriftCountAfterResize: 0,
      pendingTimerCountAfterDispose: 0,
      activeLayoutCountAfterDispose: 0,
      activeRendererCountAfterDispose: 0,
      queryP95Ms: 40,
      initialLayoutP95Ms: 500,
      hoverP95Ms: 8,
      panP95Ms: 8,
      settingsP95Ms: 10,
      resizeMaxTaskMs: 12,
      heapSampleCount: 20,
      peakHeapDeltaBytes: 12 * 1024 * 1024,
      retainedHeapDeltaBytesAfterDispose: 2 * 1024 * 1024,
    })),
  };
}

type MutableProfile = {
  -readonly [ProfileKey in keyof TopologyScaleReport["profiles"][number]]: TopologyScaleReport["profiles"][number][ProfileKey]
};

type MutableReport = {
  -readonly [Key in keyof TopologyScaleReport]: Key extends "profiles"
    ? MutableProfile[]
    : TopologyScaleReport[Key];
} & {
  appFingerprint: string;
  runtime: string;
  collectionMode: string;
};
