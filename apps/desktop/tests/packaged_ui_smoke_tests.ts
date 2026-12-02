import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { Window } from "happy-dom";

import {
  PACKAGED_UI_SMOKE_DOCUMENT_TITLE,
  PackagedGraphAttachmentEvidenceState,
  PackagedGraphEvidenceState,
  PackagedUiSmokeState,
  activateButtonByKeyboard,
  classifyGraphAttachmentDomEvidence,
  classifyPackagedAssetInspectorGeometry,
  classifyPackagedVisualFailure,
  formatPackagedViewportProgressStage,
  dispatchMacSaveShortcut,
  includePackagedViewportAction,
  packagedControlledInputSettleDelayMs,
  packagedCanvasTextEditDiagnostic,
  isCanvasTextEditActionReady,
  isCanvasVisible,
  isCanvasMutationReady,
  isNewDocumentActionReady,
  isVisualRectFullyContained,
  isNewAuthoringDocumentReady,
  isExplorationNavigationReady,
  nearestRankP95,
  packagedAssetFilterVerificationSequence,
  packagedRestoreConvergenceSurfaces,
  replaceTextAreaValue,
  requiresPackagedHomeNavigation,
  requiredGraphAttachmentResetActions,
  requiredGraphVisualResetActions,
  runPackagedUiSmoke,
  runPackagedUiSmokeRestart,
  selectFirstCanvasCatalogEntry,
  transitionPackagedUiSmoke,
  transitionPackagedGraphAttachmentEvidence,
  transitionPackagedGraphEvidence,
  validatePackagedAccessibilityRouteMeasurement,
  waitForPackagedViewportToSettle,
  waitForSelector,
} from "../src/packaged_ui_smoke.ts";

test("packaged restart selects a real saved Canvas after the disabled placeholder", () => {
  const window = new Window();
  const previousSelect = Object.getOwnPropertyDescriptor(globalThis, "HTMLSelectElement");
  const previousEvent = Object.getOwnPropertyDescriptor(globalThis, "Event");
  Object.defineProperty(globalThis, "HTMLSelectElement", { value: window.HTMLSelectElement, configurable: true });
  Object.defineProperty(globalThis, "Event", { value: window.Event, configurable: true });
  try {
    window.document.body.innerHTML = `<select data-action="select-canvas-catalog">
      <option value="" disabled selected>캔버스를 선택하세요</option>
      <option value="canvas-saved">기존 캔버스</option>
    </select>`;
    const picker = window.document.querySelector("select")!;
    const choices: string[] = [];
    picker.addEventListener("change", () => choices.push(picker.value));
    selectFirstCanvasCatalogEntry(window.document as unknown as Document);
    assert.deepEqual(choices, ["canvas-saved"]);
  } finally {
    if (previousSelect) Object.defineProperty(globalThis, "HTMLSelectElement", previousSelect);
    else Reflect.deleteProperty(globalThis, "HTMLSelectElement");
    if (previousEvent) Object.defineProperty(globalThis, "Event", previousEvent);
    else Reflect.deleteProperty(globalThis, "Event");
  }
});
import {
  MILKDOWN_REPLACE_DOCUMENT_EVENT,
  requestMilkdownDocumentReplacement,
} from "../src/milkdown_document_surface.ts";

const packagedUiSmokeSource = await readFile(new URL("../src/packaged_ui_smoke.ts", import.meta.url), "utf8");
const desktopEntrySource = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");

test("packaged asset filter verification restores the neutral all filter", () => {
  const sequence = packagedAssetFilterVerificationSequence();

  assert.deepEqual(sequence, ["all", "image", "pdf", "document", "other", "all"]);
  assert.equal(sequence.at(-1), "all");
});

test("canvas smoke waits for a ready revision and an enabled note action", () => {
  assert.equal(isCanvasMutationReady("Loading", 1, true), false);
  assert.equal(isCanvasMutationReady("Ready", Number.NaN, true), false);
  assert.equal(isCanvasMutationReady("Ready", 1, false), false);
  assert.equal(isCanvasMutationReady("Ready", 1, true), true);
});

test("canvas text edit waits for its scoped action after the new revision is ready", () => {
  assert.equal(isCanvasTextEditActionReady("Saving", 2, true), false);
  assert.equal(isCanvasTextEditActionReady("Ready", 2, false), false);
  assert.equal(isCanvasTextEditActionReady("Ready", 2, true), true);
});

test("canvas text edit diagnostics distinguish missing action and open editor", () => {
  const doc = new Window().document;
  doc.body.innerHTML = '<div data-exploration-surface="canvas" data-exploration-state="Ready"><div data-canvas-target-kind="text"></div></div>';
  assert.equal(packagedCanvasTextEditDiagnostic(doc as unknown as Document), "canvas-edit-ready-card-no-action");
  doc.body.innerHTML = '<div data-exploration-surface="canvas" data-exploration-state="Ready"><textarea data-action="edit-canvas-text"></textarea><button data-action="confirm-canvas-text-edit" disabled></button></div>';
  assert.equal(packagedCanvasTextEditDiagnostic(doc as unknown as Document), "canvas-edit-ready-editor-disabled");
});

test("document smoke waits for both Home readiness and an enabled create action", () => {
  assert.equal(isNewDocumentActionReady("Loading", true), false);
  assert.equal(isNewDocumentActionReady("Ready", false), false);
  assert.equal(isNewDocumentActionReady("Ready", true), true);
});

test("packaged document creation reports action, focus, and authoring readback failures separately", async () => {
  assert.equal(await packagedDocumentCreateFailureStage("missing-action"), "documentCreateAction");
  assert.equal(await packagedDocumentCreateFailureStage("focus-failed"), "documentCreateFocus");
  assert.equal(await packagedDocumentCreateFailureStage("readback-missing"), "documentCreateReadback");
});

test("packaged document creation waits for transient focus before keyboard activation", async () => {
  assert.equal(await packagedDocumentCreateFailureStage("focus-late"), "documentCreateReadback");
});

test("packaged smoke uses the secondary Quick Capture UI and preserves the main-window handoff", () => {
  assert.match(packagedUiSmokeSource, /start_packaged_ui_quick_capture_smoke/);
  assert.match(packagedUiSmokeSource, /metaKey:\s*true/);
  assert.match(packagedUiSmokeSource, /openDocument|Quick capture/);
  assert.match(packagedUiSmokeSource, /complete_packaged_ui_smoke/);
  assert.match(desktopEntrySource, /if \(quickCaptureWindow\) void runPackagedQuickCaptureWindowSmoke\(options\);\s*else void runPackagedUiSmoke\(options\);/);
});

test("restart packaged smoke checks completed Inbox state and captured document before the other workflow", () => {
  const restartStart = packagedUiSmokeSource.indexOf("export async function runPackagedUiSmokeRestart(");
  const restartEnd = packagedUiSmokeSource.indexOf("async function runDocumentAttachmentWorkflow(", restartStart);
  assert.ok(restartStart >= 0 && restartEnd > restartStart);
  const restart = packagedUiSmokeSource.slice(restartStart, restartEnd);
  const inbox = restart.indexOf('failureStage = "quickCaptureInboxEmpty"');
  const capturedHomeRecent = restart.indexOf('failureStage = "quickCaptureHomeRecent"');
  const capturedDocumentSearch = restart.indexOf('failureStage = "quickCaptureDocumentSearch"');
  const capturedDocumentResult = restart.indexOf('failureStage = "quickCaptureDocumentResult"');
  const capturedDocumentReadback = restart.indexOf('failureStage = "quickCaptureDocumentReadback"');
  const primaryDocument = restart.indexOf('failureStage = "document"');
  assert.ok(inbox >= 0 && capturedHomeRecent > inbox && capturedDocumentSearch > capturedHomeRecent && capturedDocumentResult > capturedDocumentSearch && capturedDocumentReadback > capturedDocumentResult && primaryDocument > capturedDocumentReadback);
  assert.match(restart, /const homeRecentDocumentId = options\.document\.querySelector\(homeRecentDocumentSelector\).*?getAttribute\("data-document-id"\)/s);
  assert.match(restart, /capturedDocumentId !== homeRecentDocumentId/);
  assert.match(restart, /submitPackagedWorkspaceSearch\(options\.document, '\[data-action="workspace-search-input"\]'/);
  assert.match(restart, /const durableDocumentId = options\.document\.querySelector\(durableDocumentSelector\).*?getAttribute\("data-document-id"\)/s);
  assert.match(restart, /await waitForAuthoringDocument\(options\.document, durableDocumentId, delay, timeout\)/);
  assert.match(restart, /inboxEmptyRestartReadbackVerified/);
  assert.match(restart, /quickCaptureDocumentRestartReadbackVerified/);
});

async function packagedDocumentCreateFailureStage(scenario: "missing-action" | "focus-failed" | "focus-late" | "readback-missing"): Promise<string> {
  const window = new Window();
  const originalButton = Object.getOwnPropertyDescriptor(globalThis, "HTMLButtonElement");
  const originalKeyboardEvent = Object.getOwnPropertyDescriptor(globalThis, "KeyboardEvent");
  Object.defineProperty(globalThis, "HTMLButtonElement", { value: window.HTMLButtonElement, configurable: true });
  Object.defineProperty(globalThis, "KeyboardEvent", { value: window.KeyboardEvent, configurable: true });
  try {
    window.document.body.innerHTML = `<div data-cabinet-home-state="Ready"></div>${scenario === "missing-action" ? "" : '<button data-action="new-document">New</button>'}`;
    if (scenario === "focus-failed") {
      const button = window.document.querySelector<HTMLButtonElement>('[data-action="new-document"]');
      if (button) button.focus = () => undefined;
    }
    if (scenario === "focus-late") {
      const button = window.document.querySelector<HTMLButtonElement>('[data-action="new-document"]');
      if (button) {
        const focus = button.focus.bind(button);
        let attempts = 0;
        button.focus = () => { if (++attempts >= 3) focus(); };
      }
    }
    const reports: Array<{ report: { failureStage: string } }> = [];
    const state = await runPackagedUiSmoke({
      async invoke(command, payload) {
        if (command === "get_packaged_ui_smoke_mode") return { enabled: true, stage: "initial" };
        if (command === "complete_packaged_ui_smoke") reports.push(payload as { report: { failureStage: string } });
        return undefined;
      },
      document: window.document,
      delay: async () => undefined,
      markerTimeoutMs: 5,
    });
    assert.equal(state, PackagedUiSmokeState.Failed);
    assert.equal(reports.length, 1);
    return reports[0].report.failureStage;
  } finally {
    if (originalButton) Object.defineProperty(globalThis, "HTMLButtonElement", originalButton);
    else Reflect.deleteProperty(globalThis, "HTMLButtonElement");
    if (originalKeyboardEvent) Object.defineProperty(globalThis, "KeyboardEvent", originalKeyboardEvent);
    else Reflect.deleteProperty(globalThis, "KeyboardEvent");
    await window.happyDOM.abort();
  }
}

test("visual canvas evidence accepts an archived but rendered canvas", () => {
  assert.equal(isCanvasVisible("Loading", 14), false);
  assert.equal(isCanvasVisible("Ready", Number.NaN), false);
  assert.equal(isCanvasVisible("Ready", 14), true);
});

test("packaged restore convergence covers every user-facing data surface", () => {
  assert.deepEqual(
    packagedRestoreConvergenceSurfaces(),
    ["Home", "Document", "Search", "Graph", "Canvas", "Assets"],
  );
});

test("packaged restore asset convergence exposes bounded substage progress", () => {
  const workflowStart = packagedUiSmokeSource.indexOf("async function runBackupRestoreWorkflow(");
  const workflowEnd = packagedUiSmokeSource.indexOf("export function packagedControlledInputSettleDelayMs", workflowStart);
  assert.ok(workflowStart >= 0 && workflowEnd > workflowStart);
  const workflow = packagedUiSmokeSource.slice(workflowStart, workflowEnd);
  const markers = [
    "restoreAssetsHome",
    "restoreAssetsDocument",
    "restoreAssetsNavigate",
    "restoreAssetsGeneration",
    "restoreAssetsSelected",
    "restoreAssetsDetail",
    "restoreAssetsLinkedDocument",
  ];
  let previousMarker = -1;
  for (const marker of markers) {
    const markerIndex = workflow.indexOf(`stage: "${marker}"`);
    assert.ok(markerIndex > previousMarker, `missing or unordered smoke progress marker: ${marker}`);
    previousMarker = markerIndex;
  }
});

test("packaged visual failure preserves stable collection detail without raw errors", () => {
  assert.deepEqual(classifyPackagedVisualFailure({
    code: "PACKAGED_VISUAL_ROUTE_FAILED",
    stage: "Graph:1440x900@100",
    detailCode: "PACKAGED_UI_ROUTE_FAILED",
  }), {
    errorCode: "PACKAGED_VISUAL_ROUTE_FAILED",
    failureStage: "Graph:1440x900@100:PACKAGED_UI_ROUTE_FAILED",
  });
  assert.deepEqual(classifyPackagedVisualFailure(new Error("raw user data")), {
    errorCode: "PACKAGED_VISUAL_UNCLASSIFIED_FAILURE",
    failureStage: "collection",
  });
  assert.deepEqual(classifyPackagedVisualFailure({ code: "ACCESSIBILITY_CONTROL_NAME_INCOMPLETE" }), {
    errorCode: "PACKAGED_VISUAL_ACCESSIBILITY_FAILED",
    failureStage: "accessibility:ACCESSIBILITY_CONTROL_NAME_INCOMPLETE",
  });
});

test("packaged accessibility route validation reports only route and stable detail", () => {
  assert.throws(() => validatePackagedAccessibilityRouteMeasurement({
    route: "Assets",
    visibleControlCount: 2,
    namedControlCount: 1,
    mainFocusReached: true,
    keyboardJourneyPassed: true,
    focusRestorationCount: 1,
    keyboardErrorCount: 0,
    focusErrorCount: 0,
    internalExposureCount: 0,
  }), (error) => {
    assert.deepEqual(error, {
      code: "PACKAGED_VISUAL_ACCESSIBILITY_FAILED",
      stage: "accessibility:Assets",
      detailCode: "ACCESSIBILITY_CONTROL_NAME_INCOMPLETE",
    });
    return true;
  });
});

test("packaged visual accessibility failures are classified without raw error messages", () => {
  assert.deepEqual(classifyPackagedVisualFailure({
    code: "PACKAGED_VISUAL_ACCESSIBILITY_FAILED",
    stage: "accessibility:Assets",
    detailCode: "ACCESSIBILITY_ROUTE_MEASUREMENT_FAILED",
  }), {
    errorCode: "PACKAGED_VISUAL_ACCESSIBILITY_FAILED",
    failureStage: "accessibility:Assets:ACCESSIBILITY_ROUTE_MEASUREMENT_FAILED",
  });
});

test("packaged visual collection does not click the disabled active Home route", () => {
  assert.equal(requiresPackagedHomeNavigation("Home"), false);
  assert.equal(requiresPackagedHomeNavigation("Graph"), true);
  assert.equal(requiresPackagedHomeNavigation(null), true);
});

test("fresh Canvas navigation accepts an explicit create action after catalog load", () => {
  assert.equal(isExplorationNavigationReady("canvas", "Idle", 1, -1, true), true);
  assert.equal(isExplorationNavigationReady("canvas", "Idle", 1, -1, false), false);
  assert.equal(isExplorationNavigationReady("graph", "Empty", 1, -1, false), true);
  assert.equal(isExplorationNavigationReady("graph", "Failed", 2, 1, false), true);
  assert.equal(isExplorationNavigationReady("assets", "Failed", 2, 1, false), true);
  assert.equal(isExplorationNavigationReady("canvas", "Ready", 1, 1, false), false);
});

test("viewport chrome evidence excludes renderer-owned semantic actions", () => {
  assert.equal(includePackagedViewportAction({ insideCanvasWorld: false, insideTopologySemanticList: false }), true);
  assert.equal(includePackagedViewportAction({ insideCanvasWorld: true, insideTopologySemanticList: false }), false);
  assert.equal(includePackagedViewportAction({ insideCanvasWorld: false, insideTopologySemanticList: true }), false);
});

test("packaged search submission yields for the controlled input state commit", () => {
  assert.equal(packagedControlledInputSettleDelayMs(), 100);
});

test("packaged restore search submits the form that owns the typed workspace input", () => {
  assert.match(packagedUiSmokeSource, /submitPackagedWorkspaceSearch\(document,\s*'\[data-action="workspace-search-input"\]',\s*PACKAGED_UI_SMOKE_DOCUMENT_TITLE\)/);
  assert.doesNotMatch(packagedUiSmokeSource, /typeTextInput\(document,\s*'\[data-action="workspace-search-input"\]'[\s\S]{0,180}click\(document,\s*'\[data-action="submit-workspace-search"\]'\)/);
});

test("packaged visual Document route can use the persistent document menu fallback", () => {
  assert.match(packagedUiSmokeSource, /openPackagedVisualDocumentRoute\(document,\s*documentId,\s*delay,\s*timeout\)/);
  assert.match(packagedUiSmokeSource, /\[data-action="navigate-document"\]/);
});

test("visual action collection excludes controls outside a clipping ancestor", () => {
  assert.equal(isVisualRectFullyContained(
    { x: 10, y: 10, width: 20, height: 20 },
    { x: 0, y: 0, width: 40, height: 40 },
  ), true);
  assert.equal(isVisualRectFullyContained(
    { x: 10, y: 30, width: 20, height: 20 },
    { x: 0, y: 0, width: 40, height: 40 },
  ), false);
});

test("packaged portrait asset inspector geometry fails closed on visual contract violations", () => {
  const valid = {
    viewport: { x: 0, y: 0, width: 760, height: 640 },
    expectedWindowSize: { width: 760, height: 640 },
    inspector: { x: 48, y: 24, width: 276, height: 590 },
    actionInspector: { x: 48, y: 24, width: 276, height: 590 },
    frame: { x: 64, y: 48, width: 244, height: 150 },
    image: { x: 72, y: 56, width: 220, height: 134 },
    refreshAction: { x: 64, y: 250, width: 244, height: 40 },
    imageDecoded: true,
    naturalWidth: 64,
    naturalHeight: 256,
    objectFit: "contain",
    previewVisible: true,
    heading: { x: 64, y: 210, width: 244, height: 30 },
    refreshActionHit: true,
  } as const;

  assert.equal(classifyPackagedAssetInspectorGeometry(valid), "verified");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    viewport: { x: 0, y: 0, width: 760, height: 600 },
    inspector: { x: 48, y: 24, width: 276, height: 550 },
  }), "verified");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    viewport: { x: 0, y: 0, width: 1440, height: 860 },
    expectedWindowSize: { width: 1440, height: 900 },
  }), "verified");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    viewport: { x: 0, y: 0, width: 740, height: 600 },
  }), "viewportWidthMismatch");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    viewport: { x: 0, y: 0, width: 760, height: 550 },
  }), "viewportHeightMismatch");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    inspector: { x: 700, y: 24, width: 276, height: 590 },
    actionInspector: { x: 700, y: 24, width: 276, height: 590 },
    frame: { x: 716, y: 48, width: 244, height: 150 },
    image: { x: 724, y: 56, width: 220, height: 134 },
    heading: { x: 716, y: 210, width: 244, height: 30 },
    refreshAction: { x: 716, y: 250, width: 244, height: 40 },
    previewVisible: false,
  }), "previewNotVisible");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    inspector: { x: 48, y: 24, width: 276, height: 700 },
  }), "verified");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    inspector: { x: 48, y: 24, width: 276, height: 350 },
    actionInspector: { x: 48, y: 200, width: 276, height: 400 },
    refreshAction: { x: 64, y: 500, width: 244, height: 40 },
  }), "verified");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    previewVisible: false,
  }), "previewNotVisible");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    heading: { x: 64, y: 600, width: 244, height: 30 },
  }), "inspectorContentOverflow");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    frame: { x: 280, y: 48, width: 244, height: 150 },
  }), "frameHorizontalOverflow");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    frame: { x: 64, y: 500, width: 244, height: 150 },
  }), "frameVerticalOverflow");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    image: { x: 280, y: 56, width: 220, height: 134 },
  }), "imageOverflow");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    heading: { x: 64, y: 190, width: 244, height: 30 },
  }), "headingOverlap");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    imageDecoded: false,
    naturalWidth: 0,
    naturalHeight: 0,
  }), "imageNotReady");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    objectFit: "cover",
  }), "imageFit");
  assert.equal(classifyPackagedAssetInspectorGeometry({
    ...valid,
    refreshActionHit: false,
  }), "refreshActionMiss");
});

test("packaged viewport smoke waits for a delayed native resize to settle in range", async () => {
  let now = 0;
  const readViewport = () => now >= 120
    ? { width: 760, height: 640 }
    : { width: 1200, height: 800 };
  const settled = await waitForPackagedViewportToSettle(
    readViewport,
    { width: 760, height: 640 },
    async (milliseconds) => { now += milliseconds; },
    500,
    () => now,
    50,
  );

  assert.equal(settled, true);
  assert.equal(now, 170);
});

test("packaged viewport smoke bounds its settle wait when the target stays clipped", async () => {
  let now = 0;
  const settled = await waitForPackagedViewportToSettle(
    () => ({ width: 760, height: 550 }),
    { width: 760, height: 640 },
    async (milliseconds) => { now += milliseconds; },
    50,
    () => now,
    20,
  );

  assert.equal(settled, false);
  assert.equal(now, 50);
});

test("packaged visual evidence waits for its configured viewport to settle", () => {
  const configureStart = packagedUiSmokeSource.indexOf("async configureViewport(viewport)");
  const configureEnd = packagedUiSmokeSource.indexOf("async openRoute(route)", configureStart);
  assert.ok(configureStart >= 0 && configureEnd > configureStart);
  const configureViewport = packagedUiSmokeSource.slice(configureStart, configureEnd);

  assert.match(configureViewport, /waitForPackagedViewportToSettle\(/);
  assert.match(configureViewport, /formatPackagedViewportProgressStage\(/);
  assert.match(configureViewport, /new PackagedVisualCollectionError\(/);
  assert.doesNotMatch(configureViewport, /await delay\(300\)/);
});

test("packaged viewport progress diagnostics contain only bounded numeric dimensions", () => {
  assert.equal(
    formatPackagedViewportProgressStage(
      { width: 760, height: 640 },
      { width: 760, height: 550 },
    ),
    "asset-preview-viewport-760x640-actual-760x550",
  );
  assert.equal(
    formatPackagedViewportProgressStage(
      { width: Number.NaN, height: 640 },
      { width: 760, height: 550 },
    ),
    "asset-preview-viewport-invalid",
  );
});

test("packaged asset smoke measures a decoded image at both narrow and standard window sizes", () => {
  assert.match(packagedUiSmokeSource, /runAssetActionWorkflow\(options\.invoke,\s*options\.document/);
  assert.match(packagedUiSmokeSource, /data-asset-inspector-preview="image"/);
  assert.match(packagedUiSmokeSource, /width: 760, height: 640, zoomPercent: 100/);
  assert.match(packagedUiSmokeSource, /width: 1440, height: 900, zoomPercent: 100/);
  assert.match(packagedUiSmokeSource, /frame\.scrollIntoView\(\{ block: "start", inline: "nearest" \}\)/);
  assert.match(packagedUiSmokeSource, /refreshAction\.scrollIntoView\(\{ block: "center", inline: "nearest" \}\)/);
  assert.match(packagedUiSmokeSource, /previewVisible,/);
  assert.match(packagedUiSmokeSource, /classifyPackagedAssetInspectorGeometry\(\{/);
  assert.match(packagedUiSmokeSource, /document\.elementFromPoint\(/);
});

test("packaged document input crosses the Milkdown transaction event boundary", () => {
  const target = new EventTarget();
  let received: unknown;
  target.addEventListener(MILKDOWN_REPLACE_DOCUMENT_EVENT, (event) => {
    received = (event as Event & { detail?: unknown }).detail;
  });

  const dispatched = requestMilkdownDocumentReplacement(
    target,
    "# Durable packaged content",
    (detail) => Object.assign(new Event(MILKDOWN_REPLACE_DOCUMENT_EVENT), { detail }),
  );

  assert.equal(dispatched, true);
  assert.deepEqual(received, { body: "# Durable packaged content" });
});

test("packaged keyboard helpers require focus and emit the macOS save shortcut", () => {
  const events: Array<{ readonly key: string; readonly metaKey: boolean }> = [];
  let focused = false;
  let clicked = 0;
  const createEvent = (key: string, options: KeyboardEventInit) => Object.assign(
    new Event("keydown", { bubbles: options.bubbles, cancelable: options.cancelable }),
    { key, metaKey: options.metaKey ?? false },
  );
  const button = {
    disabled: false,
    focus() { focused = true; },
    click() { clicked += 1; },
    dispatchEvent(event: Event) {
      events.push({ key: (event as KeyboardEvent).key, metaKey: (event as KeyboardEvent).metaKey });
      return true;
    },
  };
  activateButtonByKeyboard(button, () => focused, createEvent);
  const shortcutTarget = new EventTarget();
  shortcutTarget.addEventListener("keydown", (event) => {
    events.push({ key: (event as KeyboardEvent).key, metaKey: (event as KeyboardEvent).metaKey });
  });
  dispatchMacSaveShortcut(shortcutTarget, createEvent);
  assert.equal(clicked, 1);
  assert.deepEqual(events, [
    { key: "Enter", metaKey: false },
    { key: "s", metaKey: true },
  ]);

  assert.throws(
    () => activateButtonByKeyboard(button, () => false, createEvent),
    /PACKAGED_UI_FOCUS_FAILED/,
  );
});

test("packaged canvas text input uses the controlled textarea input boundary", () => {
  const target = new EventTarget() as EventTarget & { value: string };
  target.value = "old";
  let inputEvents = 0;
  target.addEventListener("input", () => { inputEvents += 1; });

  replaceTextAreaValue(
    target as unknown as HTMLTextAreaElement,
    "패키지 캔버스 메모 내구성 검증",
    function setValue(this: { value: string }, value: string) { this.value = value; },
  );

  assert.equal(target.value, "패키지 캔버스 메모 내구성 검증");
  assert.equal(inputEvents, 1);
});

test("document reopen waits for the asynchronously refreshed recent-document action", async () => {
  let attempts = 0;
  await waitForSelector(
    {
      querySelector(selector) {
        assert.equal(selector, '[data-action="open-recent-document"][data-document-id="doc-1"]');
        attempts += 1;
        return attempts >= 3 ? ({} as Element) : null;
      },
    },
    '[data-action="open-recent-document"][data-document-id="doc-1"]',
    async () => undefined,
    100,
  );
  assert.equal(attempts, 3);
});

test("second packaged document waits for a different authoring identity", () => {
  const root = {
    getAttribute(name: string) {
      return name === "data-document-id" ? "doc-target" : "Saved";
    },
  } as unknown as Element;
  assert.equal(isNewAuthoringDocumentReady(root, undefined), true);
  assert.equal(isNewAuthoringDocumentReady(root, "doc-target"), false);
});

test("packaged smoke follows the explicit terminal state sequence", () => {
  let state = PackagedUiSmokeState.Booting;
  state = transitionPackagedUiSmoke(state, "home_ready");
  assert.equal(state, PackagedUiSmokeState.HomeReady);
  state = transitionPackagedUiSmoke(state, "document_saved");
  assert.equal(state, PackagedUiSmokeState.DocumentSaved);
  state = transitionPackagedUiSmoke(state, "document_reopened");
  assert.equal(state, PackagedUiSmokeState.DocumentReopened);
  state = transitionPackagedUiSmoke(state, "document_version_verified");
  assert.equal(state, PackagedUiSmokeState.DocumentVersionWorkflowVerified);
  state = transitionPackagedUiSmoke(state, "graph_actions_verified");
  assert.equal(state, PackagedUiSmokeState.GraphActionsVerified);
  state = transitionPackagedUiSmoke(state, "canvas_mutations_verified");
  assert.equal(state, PackagedUiSmokeState.CanvasMutationsVerified);
  state = transitionPackagedUiSmoke(state, "asset_actions_verified");
  assert.equal(state, PackagedUiSmokeState.AssetActionsVerified);
  state = transitionPackagedUiSmoke(state, "document_attachment_verified");
  assert.equal(state, PackagedUiSmokeState.DocumentAttachmentWorkflowVerified);
  state = transitionPackagedUiSmoke(state, "cross_surface_verified");
  assert.equal(state, PackagedUiSmokeState.CrossSurfaceVerified);
  state = transitionPackagedUiSmoke(state, "backup_restore_verified");
  assert.equal(state, PackagedUiSmokeState.BackupRestoreVerified);
  state = transitionPackagedUiSmoke(state, "canvas_lifecycle_verified");
  assert.equal(state, PackagedUiSmokeState.CanvasLifecycleVerified);
  state = transitionPackagedUiSmoke(state, "canvas_recovery_verified");
  assert.equal(state, PackagedUiSmokeState.CanvasRecoveryVerified);
  state = transitionPackagedUiSmoke(state, "visual_evidence_verified");
  assert.equal(state, PackagedUiSmokeState.VisualEvidenceVerified);
  state = transitionPackagedUiSmoke(state, "route_ready");
  assert.equal(state, PackagedUiSmokeState.RoutesMeasured);
  state = transitionPackagedUiSmoke(state, "samples_ready");
  assert.equal(state, PackagedUiSmokeState.NativeReadsMeasured);
  state = transitionPackagedUiSmoke(state, "report_ready");
  assert.equal(state, PackagedUiSmokeState.Reporting);
  state = transitionPackagedUiSmoke(state, "reported");
  assert.equal(state, PackagedUiSmokeState.Passed);
});

test("invalid transitions and failures terminate without hidden flags", () => {
  assert.equal(
    transitionPackagedUiSmoke(PackagedUiSmokeState.Booting, "samples_ready"),
    PackagedUiSmokeState.Failed,
  );
  assert.equal(
    transitionPackagedUiSmoke(PackagedUiSmokeState.HomeReady, "failed"),
    PackagedUiSmokeState.Failed,
  );
});

test("packaged graph evidence enforces save, projection, global route, and document-local order", () => {
  let state = PackagedGraphEvidenceState.TargetSaving;
  state = transitionPackagedGraphEvidence(state, "target_saved");
  assert.equal(state, PackagedGraphEvidenceState.SourceSaving);
  state = transitionPackagedGraphEvidence(state, "source_saved");
  assert.equal(state, PackagedGraphEvidenceState.ProjectionWaiting);
  state = transitionPackagedGraphEvidence(state, "projection_ready");
  assert.equal(state, PackagedGraphEvidenceState.GlobalVerifying);
  state = transitionPackagedGraphEvidence(state, "global_verified");
  assert.equal(state, PackagedGraphEvidenceState.LocalVerifying);
  state = transitionPackagedGraphEvidence(state, "local_verified");
  assert.equal(state, PackagedGraphEvidenceState.Verified);
  assert.equal(
    transitionPackagedGraphEvidence(PackagedGraphEvidenceState.TargetSaving, "global_verified"),
    PackagedGraphEvidenceState.Failed,
  );
});

test("packaged graph attachment evidence requires local global and exact asset route order", () => {
  let state = PackagedGraphAttachmentEvidenceState.LocalVerifying;
  state = transitionPackagedGraphAttachmentEvidence(state, "local_verified");
  assert.equal(state, PackagedGraphAttachmentEvidenceState.GlobalVerifying);
  state = transitionPackagedGraphAttachmentEvidence(state, "global_verified");
  assert.equal(state, PackagedGraphAttachmentEvidenceState.RouteVerifying);
  state = transitionPackagedGraphAttachmentEvidence(state, "route_verified");
  assert.equal(state, PackagedGraphAttachmentEvidenceState.Verified);
  assert.equal(
    transitionPackagedGraphAttachmentEvidence(PackagedGraphAttachmentEvidenceState.LocalVerifying, "route_verified"),
    PackagedGraphAttachmentEvidenceState.Failed,
  );
});

test("packaged visual graph treats the Graph route as global and resets only relation filters", () => {
  assert.deepEqual(requiredGraphVisualResetActions({
    incomingOnlyActive: true,
  }), ["graph-toggle-direction"]);
  assert.deepEqual(requiredGraphVisualResetActions({
    incomingOnlyActive: false,
  }), []);
});

test("packaged attachment graph resets outgoing direction and enables assets without changing scope", () => {
  assert.deepEqual(requiredGraphAttachmentResetActions({
    incomingOnlyActive: true,
    assetsActive: false,
  }), ["graph-toggle-direction", "graph-toggle-assets"]);
  assert.deepEqual(requiredGraphAttachmentResetActions({
    incomingOnlyActive: false,
    assetsActive: true,
  }), []);
});

test("packaged attachment graph failure classification is structural and deterministic", () => {
  assert.equal(classifyGraphAttachmentDomEvidence({
    filtersReady: false,
    exactNode: false,
    exactEdge: false,
    anyAttachmentEdge: false,
    safeLabel: false,
  }), "filter");
  assert.equal(classifyGraphAttachmentDomEvidence({ filtersReady: true, exactNode: false, exactEdge: false, anyAttachmentEdge: false, safeLabel: false }), "node");
  assert.equal(classifyGraphAttachmentDomEvidence({ filtersReady: true, exactNode: true, exactEdge: false, anyAttachmentEdge: true, safeLabel: true }), "identity");
  assert.equal(classifyGraphAttachmentDomEvidence({ filtersReady: true, exactNode: true, exactEdge: true, anyAttachmentEdge: true, safeLabel: false }), "label");
  assert.equal(classifyGraphAttachmentDomEvidence({ filtersReady: true, exactNode: true, exactEdge: true, anyAttachmentEdge: true, safeLabel: true }), "verified");
});

test("nearest-rank p95 is deterministic for the bounded sample set", () => {
  const samples = Array.from({ length: 200 }, (_, index) => index + 1);
  assert.equal(nearestRankP95(samples), 190);
  assert.equal(nearestRankP95([]), 0);
});

test("normal desktop mode performs no UI automation", async () => {
  let queried = false;
  const state = await runPackagedUiSmoke({
    async invoke(command) {
      assert.equal(command, "get_packaged_ui_smoke_mode");
      return { enabled: false };
    },
    document: {
      querySelector() {
        queried = true;
        return null;
      },
    },
  });
  assert.equal(state, PackagedUiSmokeState.Disabled);
  assert.equal(queried, false);
});

test("scale evidence mode dispatches only the isolated scale runner", async () => {
  const commands: string[] = [];
  const state = await runPackagedUiSmoke({
    async invoke(command) {
      commands.push(command);
      if (command === "get_packaged_ui_smoke_mode") {
        return { enabled: true, stage: "scaleEvidence" };
      }
      if (command === "get_packaged_topology_scale_identity") {
        return {
          enabled: true,
          sourceFingerprint: "a".repeat(64),
          appFingerprint: "b".repeat(64),
        };
      }
      return undefined;
    },
    document: { querySelector: () => null },
    collectScaleReport: async () => {
      throw new Error("expected isolated collection failure");
    },
  });

  assert.equal(state, PackagedUiSmokeState.Failed);
  assert.deepEqual(commands, [
    "get_packaged_ui_smoke_mode",
    "get_packaged_topology_scale_identity",
    "complete_packaged_topology_scale_smoke",
  ]);
});

test("restart mode fails closed when durable attachment readback is unavailable", async () => {
  const reports: unknown[] = [];
  const state = await runPackagedUiSmoke({
    async invoke(command, payload) {
      if (command === "get_packaged_ui_smoke_mode") {
        return { enabled: true, stage: "restartVerification" };
      }
      assert.equal(command, "complete_packaged_ui_smoke_restart");
      reports.push(payload);
      return undefined;
    },
    document: { querySelector: () => null },
    delay: async () => undefined,
    markerTimeoutMs: 1,
  });

  assert.equal(state, PackagedUiSmokeState.Failed);
  assert.deepEqual(reports, [{
    report: {
      attachmentRestartReadbackVerified: false,
      canvasTextRestartReadbackVerified: false,
      quickCaptureDocumentRestartReadbackVerified: false,
      inboxEmptyRestartReadbackVerified: false,
      errorCount: 1,
      failureStage: "home",
    },
  }]);
});

test("restart verification requires an empty Inbox and Home recent shortcut before Search readback", async () => {
  const selectors: string[] = [];
  const reports: unknown[] = [];
  await runPackagedUiSmokeRestart({
    async invoke(_command, payload) { reports.push(payload); return undefined; },
    document: {
      querySelector(selector) {
        selectors.push(selector);
        if (selector === "[data-cabinet-home-state]") {
          return { getAttribute: () => "Ready" } as unknown as Element;
        }
        if (selector === ".inbox-summary") {
          return { textContent: "새 Inbox 항목이 없습니다." } as unknown as Element;
        }
        return null;
      },
    },
    delay: async () => undefined,
    markerTimeoutMs: 1,
  });

  assert.ok(selectors.includes(".inbox-summary"));
  assert.ok(selectors.includes('[data-action="open-recent-document"][data-document-title="Packaged quick capture smoke"]'));
  assert.equal(selectors.includes('[data-action="workspace-search-input"]'), false);
  assert.match(JSON.stringify(reports), /quickCaptureHomeRecent/u);
});

test("restart verification does not require background WebView focus for durable tab readback", async () => {
  const source = await import("node:fs/promises").then((fs) =>
    fs.readFile(new URL("../src/packaged_ui_smoke.ts", import.meta.url), "utf8")
  );

  assert.match(
    source,
    /openDocumentInspectorTab\(options\.document, "attachments", delay, timeout, "pointer"\)/,
  );
  assert.match(source, /activation: "keyboard" \| "pointer" = "keyboard"/);
});
