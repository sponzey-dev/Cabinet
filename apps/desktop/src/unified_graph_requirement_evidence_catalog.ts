import type { RequirementEvidenceClass, RequirementEvidenceMapping } from "./requirement_evidence_mapping_contract.ts";

type TestReference = Readonly<{ source: string; testName: string }>;

const requirementIds = Object.freeze(
  Array.from({ length: 26 }, (_, index) => `GRAPH-${String(index + 18).padStart(3, "0")}`),
);

const ref = (file: string, testName: string): TestReference => Object.freeze({
  source: `apps/desktop/tests/${file}`,
  testName,
});

const claim = (
  requirementId: string,
  evidence: TestReference,
  evidenceClass: RequirementEvidenceClass = "typescript_test",
): RequirementEvidenceMapping => Object.freeze({ requirementId, evidenceClass, ...evidence });

export function createUnifiedGraphRequirementIds(): readonly string[] {
  return requirementIds;
}

export function unifiedGraphAggregateRequirementIds(): readonly string[] {
  return Object.freeze(["GRAPH-042", "GRAPH-043"]);
}

export function createUnifiedGraphRequirementEvidenceMappings(): readonly RequirementEvidenceMapping[] {
  return Object.freeze([
    claim("GRAPH-018", ref("topology_viewer_registration_tests.ts", "all current node viewers declare one compatible mode and rendering strategy")),
    claim("GRAPH-019", ref("node_viewer_interaction_policy_tests.ts", "graph click opens a navigable node while canvas click only selects it")),
    claim("GRAPH-020", ref("node_viewer_interaction_policy_tests.ts", "pointer hover and keyboard focus request the same neighborhood emphasis")),
    claim("GRAPH-021", ref("topology_visual_orchestrator_tests.ts", "topology orchestrator preserves positions and active layout when only selection changes")),
    claim("GRAPH-022", ref("node_viewer_interaction_policy_tests.ts", "graph click opens a navigable node while canvas click only selects it")),
    claim("GRAPH-023", ref("topology_visual_orchestrator_tests.ts", "topology orchestrator pins dragged position and preserves it across later layout results")),
    claim("GRAPH-024", ref("react_topology_visual_host_accessibility_tests.ts", "topology context action presenter exposes only executable safe actions")),
    claim("GRAPH-025", ref("react_topology_visual_host_accessibility_tests.ts", "topology keyboard command maps bounded zoom pan clear and context intents")),
    claim("GRAPH-026", ref("desktop_graph_controller_tests.ts", "Graph controller automatically loads every authoritative global page including isolated documents")),
    claim("GRAPH-027", ref("desktop_graph_controller_tests.ts", "Graph controller stops repeated opaque cursors as explicit incomplete failure")),
    claim("GRAPH-028", ref("desktop_graph_controller_tests.ts", "Graph controller rejects a continuation from a different source revision")),
    claim("GRAPH-029", ref("desktop_graph_controller_tests.ts", "Graph controller accumulates global cursor pages without losing selection")),
    claim("GRAPH-030", ref("desktop_graph_controller_tests.ts", "Graph controller treats an explicit center document load as a local document graph")),
    claim("GRAPH-031", ref("topology_visual_filter_tests.ts", "topology visual filter searches safe labels and keeps only complete edges")),
    claim("GRAPH-032", ref("topology_group_policy_tests.ts", "group policy returns the first enabled safe match by deterministic priority")),
    claim("GRAPH-033", ref("topology_visual_preference_tests.ts", "preferred renderer model applies mode groups without changing topology")),
    claim("GRAPH-034", ref("forceatlas2_topology_layout_adapter_tests.ts", "force mapper gives each bounded slider one deterministic layout meaning")),
    claim("GRAPH-035", ref("topology_visual_orchestrator_tests.ts", "topology orchestrator reset removes temporary positions starts a new layout and fits")),
    claim("GRAPH-036", ref("topology_visual_orchestrator_tests.ts", "topology orchestrator owns camera resize and deterministic disposal")),
    claim("GRAPH-037", ref("topology_visual_orchestrator_tests.ts", "topology orchestrator applies transient neighborhood emphasis and restores base emphasis without layout")),
    claim("GRAPH-038", ref("graph_refresh_coordinator_tests.ts", "Graph refresh coordinator executes global, local, and home targets")),
    claim("GRAPH-039", ref("graph_refresh_coordinator_tests.ts", "Graph refresh coordinator ignores stale completion and drains the newest request")),
    claim("GRAPH-040", ref("graph_timeline_controller_tests.ts", "timeline state preserves cursor through pause and restores the full graph at terminal states")),
    claim("GRAPH-041", ref("desktop_graph_preference_tests.ts", "updating one graph mode preserves the other mode")),
    claim("GRAPH-042", {
      source: "current.package.initial-restart",
      testName: "current.package.initial-restart",
    }, "package"),
    claim("GRAPH-043", {
      source: "current.package.scale-1k-5k-10k",
      testName: "current.package.scale-1k-5k-10k",
    }, "benchmark"),
  ]);
}
