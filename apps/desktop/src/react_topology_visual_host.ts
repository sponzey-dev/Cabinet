import React, { useEffect, useMemo, useRef, useState } from "react";
import { Maximize2, Pause, Play, RotateCcw, ZoomIn, ZoomOut } from "lucide-react";

import { ForceAtlas2TopologyLayoutAdapter } from "./forceatlas2_topology_layout_adapter.ts";
import { SigmaTopologyRendererAdapter } from "./sigma_topology_renderer_adapter.ts";
import { TopologyVisualOrchestrator } from "./topology_visual_orchestrator.ts";
import type { TopologyRendererModel } from "./topology_renderer_port.ts";
import {
  cameraPreferenceFromRenderer,
  rendererCameraFromPreference,
  type DesktopGraphCameraPreference,
} from "./desktop_graph_preference.ts";
import { createTopologyResizeCoalescer } from "./topology_resize_coalescer.ts";
import { createTopologyForceUpdateScheduler } from "./topology_visual_preference.ts";
import {
  createTopologyViewerCapability,
  type TopologyViewerMode,
} from "./topology_viewer_contract.ts";
import {
  buildGraphTimelinePlan,
  createIdleGraphTimelineState,
  projectGraphTimelineVisibility,
  transitionGraphTimeline,
  type GraphTimelineEvent,
  type GraphTimelineState,
} from "./graph_timeline_controller.ts";
import { applyGraphTimelineRendererVisibility } from "./graph_timeline_renderer_projection.ts";
import { createGraphTimelineTickScheduler } from "./graph_timeline_tick_scheduler.ts";

export interface TopologySemanticNode {
  readonly identity: string;
  readonly label: string;
  readonly kind: TopologyRendererModel["nodes"][number]["kind"];
  readonly kindLabel: string;
  readonly canNavigate: boolean;
  readonly createdAtEpochMs?: number;
}

export interface TopologyContextAction {
  readonly id: "select" | "open";
  readonly label: string;
}

export function createTopologyContextActions(
  node: TopologySemanticNode,
): readonly TopologyContextAction[] {
  return Object.freeze([
    Object.freeze({ id: "select" as const, label: "선택" }),
    ...(node.canNavigate
      ? [Object.freeze({ id: "open" as const, label: "열기" })]
      : []),
  ]);
}

export type TopologySemanticFocusKey = "ArrowDown" | "ArrowUp" | "Home" | "End";

export type TopologyKeyboardCommand =
  | Readonly<{ readonly type: "Zoom"; readonly deltaPercent: number }>
  | Readonly<{ readonly type: "Pan"; readonly delta: Readonly<{ readonly x: number; readonly y: number }> }>
  | Readonly<{ readonly type: "Clear" }>
  | Readonly<{ readonly type: "Context" }>;

export function resolveTopologyKeyboardCommand(
  key: string,
  shiftKey: boolean,
): TopologyKeyboardCommand | undefined {
  if (key === "+" || key === "=") return Object.freeze({ type: "Zoom", deltaPercent: 25 });
  if (key === "-" || key === "_") return Object.freeze({ type: "Zoom", deltaPercent: -25 });
  const distance = shiftKey ? 0.12 : 0.04;
  if (key === "ArrowLeft") return Object.freeze({ type: "Pan", delta: Object.freeze({ x: -distance, y: 0 }) });
  if (key === "ArrowRight") return Object.freeze({ type: "Pan", delta: Object.freeze({ x: distance, y: 0 }) });
  if (key === "ArrowUp") return Object.freeze({ type: "Pan", delta: Object.freeze({ x: 0, y: -distance }) });
  if (key === "ArrowDown") return Object.freeze({ type: "Pan", delta: Object.freeze({ x: 0, y: distance }) });
  if (key === "Escape") return Object.freeze({ type: "Clear" });
  if (key === "F10" && shiftKey) return Object.freeze({ type: "Context" });
  return undefined;
}

export function nextTopologySemanticFocus(
  keys: readonly string[],
  currentKey: string | undefined,
  key: TopologySemanticFocusKey,
): string | undefined {
  if (keys.length === 0) return undefined;
  if (key === "Home") return keys[0];
  if (key === "End") return keys[keys.length - 1];
  const currentIndex = keys.indexOf(currentKey ?? "");
  if (currentIndex < 0) return keys[0];
  const delta = key === "ArrowDown" ? 1 : -1;
  return keys[(currentIndex + delta + keys.length) % keys.length];
}

export function ReactTopologyVisualHost({
  model,
  semanticNodes,
  onNodeSelected,
  onNodeActivated,
  cameraPreference,
  onCameraPreferenceChanged,
  initiallyPaused = false,
  mode = "global",
  onNodeContextRequested,
}: {
  readonly model: TopologyRendererModel;
  readonly semanticNodes: readonly TopologySemanticNode[];
  readonly onNodeSelected: (key: string) => void;
  readonly onNodeActivated: (key: string) => void;
  readonly cameraPreference?: DesktopGraphCameraPreference;
  readonly onCameraPreferenceChanged?: (camera: DesktopGraphCameraPreference) => void;
  readonly initiallyPaused?: boolean;
  readonly mode?: TopologyViewerMode;
  readonly onNodeContextRequested?: (key: string, point: Readonly<{ readonly x: number; readonly y: number }>) => void;
}): React.ReactElement {
  const e = React.createElement;
  const capability = createTopologyViewerCapability(mode);
  const candidateTimelinePlan = buildGraphTimelinePlan(semanticNodes);
  const timelineKey = graphTimelinePlanKey(candidateTimelinePlan);
  const timelinePlan = useMemo(
    () => candidateTimelinePlan,
    [timelineKey],
  );
  const idleTimeline = useMemo(
    () => createIdleGraphTimelineState(timelinePlan),
    [timelinePlan],
  );
  const [timelineSession, setTimelineSession] = useState<Readonly<{
    readonly key: string;
    readonly state: GraphTimelineState;
  }>>(() => Object.freeze({ key: timelineKey, state: idleTimeline }));
  const timelineState = timelineSession.key === timelineKey
    ? timelineSession.state
    : idleTimeline;
  const timelineEdges = useMemo(
    () => model.edges.map((edge) => Object.freeze({
      id: edge.key,
      sourceId: edge.sourceKey,
      targetId: edge.targetKey,
    })),
    [model.edges],
  );
  const timelineVisibility = useMemo(
    () => projectGraphTimelineVisibility(
      semanticNodes,
      timelineEdges,
      timelinePlan,
      timelineState,
    ),
    [semanticNodes, timelineEdges, timelinePlan, timelineState],
  );
  const timelineModel = useMemo(
    () => applyGraphTimelineRendererVisibility(model, timelineVisibility),
    [model, timelineVisibility],
  );
  const visibleSemanticNodes = useMemo(
    () => {
      const visibleKeys = new Set(timelineModel.nodes.filter(node => node.hidden !== true).map(node => node.key));
      const semanticKeys = new Set(semanticNodes.map(node => node.identity));
      return [
        ...semanticNodes.filter(node => visibleKeys.has(node.identity)),
        ...timelineModel.nodes
          .filter(node => node.kind === "tag" && visibleKeys.has(node.key) && !semanticKeys.has(node.key))
          .map(node => ({ identity: node.key, label: node.title, kind: "tag" as const, kindLabel: "태그", canNavigate: false })),
      ];
    },
    [semanticNodes, timelineModel],
  );
  const visibleEdges = useMemo(
    () => timelineModel.edges.filter((edge) => edge.hidden !== true),
    [timelineModel.edges],
  );
  const hostRef = useRef<HTMLDivElement | null>(null);
  const orchestratorRef = useRef<TopologyVisualOrchestrator<HTMLElement> | null>(null);
  const mountedRef = useRef(false);
  const modelRef = useRef(timelineModel);
  const semanticNodesRef = useRef(visibleSemanticNodes);
  const callbackRef = useRef({ onNodeSelected, onNodeActivated, onCameraPreferenceChanged, onNodeContextRequested });
  const restoringCameraRef = useRef(Boolean(cameraPreference));
  const appliedForcesKeyRef = useRef(forcesKey(timelineModel.forces));
  const forceSchedulerRef = useRef(createTopologyForceUpdateScheduler({
    delayMs: 140,
    schedule: (run, delayMs) => globalThis.setTimeout(run, delayMs),
    cancel: (handle) => globalThis.clearTimeout(handle as number),
  }));
  const semanticButtonRefs = useRef(new Map<string, HTMLButtonElement>());
  const [visualState, setVisualState] = useState<"Initializing" | "Ready" | "Failed">("Initializing");
  const [zoomPercent, setZoomPercent] = useState(cameraPreference?.zoomPercent ?? 100);
  const [layoutPaused, setLayoutPaused] = useState(initiallyPaused);
  const [contextMenu, setContextMenu] = useState<Readonly<{
    readonly key: string;
    readonly point: Readonly<{ readonly x: number; readonly y: number }>;
  }> | undefined>();
  const selectedKey = timelineModel.nodes.find((node) => node.selected && node.hidden !== true)?.key;
  const [focusedKey, setFocusedKey] = useState<string | undefined>(() => selectedKey ?? visibleSemanticNodes[0]?.identity);
  modelRef.current = timelineModel;
  semanticNodesRef.current = visibleSemanticNodes;
  callbackRef.current = { onNodeSelected, onNodeActivated, onCameraPreferenceChanged, onNodeContextRequested };

  useEffect(() => {
    const keys = new Set(visibleSemanticNodes.map((node) => node.identity));
    if (selectedKey && keys.has(selectedKey)) {
      setFocusedKey(selectedKey);
      return;
    }
    setFocusedKey((current) => current && keys.has(current) ? current : visibleSemanticNodes[0]?.identity);
  }, [selectedKey, visibleSemanticNodes]);

  useEffect(() => {
    if (contextMenu && !visibleSemanticNodes.some((node) => node.identity === contextMenu.key)) {
      setContextMenu(undefined);
    }
  }, [contextMenu, visibleSemanticNodes]);

  useEffect(() => {
    setTimelineSession((current) => current.key === timelineKey
      ? current
      : Object.freeze({ key: timelineKey, state: idleTimeline }));
  }, [idleTimeline, timelineKey]);

  useEffect(() => {
    if (!capability.controls.timeline || timelineState.phase !== "Playing") return undefined;
    if (prefersReducedMotion()) {
      setTimelineSession(Object.freeze({
        key: timelineKey,
        state: transitionGraphTimeline(timelineState, { type: "Finish" }, timelinePlan),
      }));
      return undefined;
    }
    const scheduler = createGraphTimelineTickScheduler({
      schedule: (callback, delayMs) => globalThis.setTimeout(callback, delayMs),
      cancel: (handle) => globalThis.clearTimeout(handle as ReturnType<typeof setTimeout>),
    });
    scheduler.request(() => {
      setTimelineSession((current) => {
        if (current.key !== timelineKey || current.state.phase !== "Playing") return current;
        return Object.freeze({
          key: timelineKey,
          state: transitionGraphTimeline(current.state, { type: "Tick" }, timelinePlan),
        });
      });
    }, 320);
    return () => scheduler.dispose();
  }, [capability.controls.timeline, timelineKey, timelinePlan, timelineState]);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return undefined;
    let active = true;
    const renderer = new SigmaTopologyRendererAdapter<HTMLElement>();
    const layout = new ForceAtlas2TopologyLayoutAdapter();
    const orchestrator = new TopologyVisualOrchestrator(renderer, layout, {
      onNodeSelected: (key) => callbackRef.current.onNodeSelected(key),
      onNodeActivated: (key) => callbackRef.current.onNodeActivated(key),
      onNodeContextRequested: (key, point) => {
        if (!semanticNodesRef.current.some((node) => node.identity === key)) return;
        setContextMenu(Object.freeze({ key, point: Object.freeze({ ...point }) }));
        callbackRef.current.onNodeContextRequested?.(key, point);
      },
      onBackgroundActivated: () => setContextMenu(undefined),
      onFailure: () => setVisualState("Failed"),
      onInitialLayoutSettled: () => {
        if (active) setVisualState("Ready");
      },
      onLayoutPaused: setLayoutPaused,
      onCameraChanged: (camera) => {
        const preference = cameraPreferenceFromRenderer(camera);
        if (!preference) return;
        setZoomPercent(preference.zoomPercent);
        if (!restoringCameraRef.current) callbackRef.current.onCameraPreferenceChanged?.(preference);
      },
    }, capability);
    orchestratorRef.current = orchestrator;
    const reducedMotion = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
    const resizeCoalescer = createTopologyResizeCoalescer(createBrowserFrameScheduler(), (viewport) => {
      if (active) orchestrator.resize(viewport);
    });
    const resize = () => {
      const bounds = host.getBoundingClientRect();
      resizeCoalescer.schedule({ width: bounds.width, height: bounds.height, pixelRatio: globalThis.devicePixelRatio || 1 });
    };
    const mountedModel = modelRef.current;
    void orchestrator.mount(
      host,
      mountedModel,
      reducedMotion,
      cameraPreference ? rendererCameraFromPreference(cameraPreference) : undefined,
      initiallyPaused,
    ).then(() => {
      if (!active) return;
      restoringCameraRef.current = false;
      mountedRef.current = true;
      if (modelRef.current !== mountedModel) orchestrator.update(modelRef.current, reducedMotion);
      resize();
      globalThis.addEventListener?.("resize", resize);
    }).catch(() => {
      if (active) setVisualState("Failed");
    });
    return () => {
      active = false;
      mountedRef.current = false;
      globalThis.removeEventListener?.("resize", resize);
      resizeCoalescer.dispose();
      forceSchedulerRef.current.dispose();
      orchestrator.dispose();
      orchestratorRef.current = null;
    };
  }, []);

  useEffect(() => {
    if (!mountedRef.current) return;
    const reducedMotion = prefersReducedMotion();
    orchestratorRef.current?.update(timelineModel, reducedMotion);
    const key = forcesKey(timelineModel.forces);
    if (timelineModel.forces && key !== appliedForcesKeyRef.current) {
      forceSchedulerRef.current.queue(timelineModel.forces, (forces) => {
        appliedForcesKeyRef.current = forcesKey(forces);
        orchestratorRef.current?.applyForces(forces, reducedMotion);
      });
    }
  }, [timelineModel]);

  const changeZoom = (next: number) => {
    if (!mountedRef.current) return;
    orchestratorRef.current?.setZoomPercent(next);
    setZoomPercent(next);
  };
  const fit = () => {
    if (!mountedRef.current) return;
    orchestratorRef.current?.fit();
    setZoomPercent(100);
  };
  const resetLayout = () => {
    if (!mountedRef.current) return;
    orchestratorRef.current?.resetLayout(prefersReducedMotion());
    setLayoutPaused(false);
    setZoomPercent(100);
  };
  const toggleLayout = () => {
    if (!mountedRef.current) return;
    if (layoutPaused) orchestratorRef.current?.resumeLayout(prefersReducedMotion());
    else orchestratorRef.current?.pauseLayout();
    setLayoutPaused(!layoutPaused);
  };
  const dispatchTimeline = (event: GraphTimelineEvent) => {
    setTimelineSession((current) => {
      const state = current.key === timelineKey ? current.state : idleTimeline;
      return Object.freeze({
        key: timelineKey,
        state: transitionGraphTimeline(state, event, timelinePlan),
      });
    });
  };
  const moveSemanticFocus = (key: TopologySemanticFocusKey) => {
    const next = nextTopologySemanticFocus(visibleSemanticNodes.map((node) => node.identity), focusedKey, key);
    if (!next) return;
    setFocusedKey(next);
    globalThis.queueMicrotask(() => semanticButtonRefs.current.get(next)?.focus());
  };
  const selectedLabel = visibleSemanticNodes.find((node) => node.identity === selectedKey)?.label;
  const semanticLabels = new Map(visibleSemanticNodes.map((node) => [node.identity, node.label]));
  const handleKeyboard = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (event.defaultPrevented || isEditableKeyboardTarget(event.target)) return;
    const command = resolveTopologyKeyboardCommand(event.key, event.shiftKey);
    if (!command) return;
    event.preventDefault();
    if (command.type === "Zoom" && capability.controls.camera) {
      changeZoom(Math.max(50, Math.min(200, zoomPercent + command.deltaPercent)));
      return;
    }
    if (command.type === "Pan" && capability.controls.camera) {
      orchestratorRef.current?.panBy(command.delta);
      return;
    }
    if (command.type === "Clear") {
      setContextMenu(undefined);
      orchestratorRef.current?.clearTransientInteraction();
      return;
    }
    if (!focusedKey) return;
    const bounds = semanticButtonRefs.current.get(focusedKey)?.getBoundingClientRect();
    const point = Object.freeze({
      x: bounds?.left ?? 0,
      y: bounds?.bottom ?? 0,
    });
    setContextMenu(Object.freeze({ key: focusedKey, point }));
    callbackRef.current.onNodeContextRequested?.(focusedKey, point);
  };
  const contextNode = contextMenu
    ? visibleSemanticNodes.find((node) => node.identity === contextMenu.key)
    : undefined;
  const contextActions = contextNode ? createTopologyContextActions(contextNode) : [];
  const runContextAction = (action: TopologyContextAction) => {
    if (!contextNode) return;
    if (action.id === "select") onNodeSelected(contextNode.identity);
    if (action.id === "open" && contextNode.canNavigate) onNodeActivated(contextNode.identity);
    setContextMenu(undefined);
  };

  return e(
    "div",
    {
      className: `topology-visual-host state-${visualState.toLowerCase()}`,
      "data-topology-visual-state": visualState,
      "data-topology-viewer-mode": mode,
      "data-graph-camera-zoom": capability.controls.camera ? zoomPercent : undefined,
      "data-topology-keyboard-surface": "enabled",
      tabIndex: 0,
      "aria-label": "지식 지도 탐색",
      onKeyDown: handleKeyboard,
      onContextMenu: (event) => event.preventDefault(),
    },
    e("div", { ref: hostRef, className: "topology-renderer-host", "data-topology-renderer-host": "accelerated", "aria-hidden": "true" }),
    contextMenu && contextNode && contextActions.length
      ? e(
          "div",
          {
            className: "topology-node-context-menu",
            role: "menu",
            "aria-label": `${contextNode.label} 작업`,
            style: {
              left: `${Math.max(8, contextMenu.point.x)}px`,
              top: `${Math.max(8, contextMenu.point.y)}px`,
            },
          },
          contextActions.map((action) => e("button", {
            key: action.id,
            type: "button",
            role: "menuitem",
            "data-action": `graph-context-${action.id}`,
            onClick: () => runContextAction(action),
          }, action.label)),
        )
      : null,
    visualState === "Initializing"
      ? e("p", { className: "topology-layout-status", role: "status" }, "지식 지도를 배치하는 중입니다.")
      : null,
    visualState === "Failed"
      ? e("p", { className: "topology-renderer-failure", role: "alert" }, "가속 지도를 표시하지 못했습니다. 문서 목록으로 계속 탐색할 수 있습니다.")
      : null,
    e(
      "nav",
      { className: "topology-semantic-list", "data-topology-semantic-list": "available", "aria-label": "지도 문서 목록" },
      e("ul", null, visibleSemanticNodes.map((node) => e(
        "li",
        { key: node.identity },
        e("button", {
          type: "button",
          "data-action": "select-graph-node",
          "data-graph-node-id": node.identity,
          tabIndex: focusedKey === node.identity ? 0 : -1,
          "aria-current": selectedKey === node.identity ? "true" : undefined,
          ref: (element: HTMLButtonElement | null) => {
            if (element) semanticButtonRefs.current.set(node.identity, element);
            else semanticButtonRefs.current.delete(node.identity);
          },
          onFocus: () => setFocusedKey(node.identity),
          onClick: () => capability.clickBehavior === "activate" && node.canNavigate
            ? onNodeActivated(node.identity)
            : onNodeSelected(node.identity),
          onKeyDown: (event: React.KeyboardEvent<HTMLButtonElement>) => {
            if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) {
              event.preventDefault();
              moveSemanticFocus(event.key as TopologySemanticFocusKey);
              return;
            }
            if (event.key === "Enter" && node.canNavigate) {
              event.preventDefault();
              onNodeActivated(node.identity);
            }
          },
        }, e("strong", null, node.label), e("small", null, node.kindLabel)),
        node.canNavigate && (node.kind === "document" || node.kind === "attachment")
          ? e("button", {
              type: "button",
              className: "topology-semantic-open",
              "data-action": node.kind === "attachment" ? "open-graph-asset" : "open-graph-document",
              tabIndex: -1,
              "aria-label": `${node.label} 열기`,
              onClick: () => onNodeActivated(node.identity),
            }, "열기")
          : null,
      ))),
    ),
    e(
      "ul",
      {
        className: "topology-semantic-edge-list",
        "data-topology-semantic-edges": "available",
        "aria-label": "지도 연결 목록",
      },
      visibleEdges.map((edge) => e(
        "li",
        {
          key: edge.key,
          "data-edge-kind": edge.kind,
          "data-edge-source-id": edge.sourceKey,
          "data-edge-target-id": edge.targetKey,
        },
        `${semanticLabels.get(edge.sourceKey) ?? "알 수 없는 항목"} → ${semanticLabels.get(edge.targetKey) ?? "알 수 없는 항목"}`,
      )),
    ),
    e(
      "p",
      { className: "topology-accessibility-summary", role: "status", "aria-live": "polite" },
      `노드 ${visibleSemanticNodes.length}개, 연결 ${visibleEdges.length}개${selectedLabel ? `, 선택: ${selectedLabel}` : ""}`,
    ),
    capability.controls.timeline
      ? e(
          "div",
          { className: "graph-timeline-controls", role: "group", "aria-label": "시간순 보기" },
          e("span", { className: "graph-timeline-status", "aria-live": "polite" }, graphTimelineStatus(timelineState)),
          timelineState.phase === "Playing"
            ? e("button", { type: "button", "data-action": "graph-pause-timeline", disabled: visualState !== "Ready", "aria-label": "시간순 보기 일시정지", title: "시간순 보기 일시정지", onClick: () => dispatchTimeline({ type: "Pause" }) }, e(Pause, { size: 15, "aria-hidden": true }))
            : timelineState.phase === "Paused"
              ? e("button", { type: "button", "data-action": "graph-resume-timeline", disabled: visualState !== "Ready", "aria-label": "시간순 보기 재개", title: "시간순 보기 재개", onClick: () => dispatchTimeline({ type: "Resume" }) }, e(Play, { size: 15, "aria-hidden": true }))
              : e("button", { type: "button", "data-action": "graph-play-timeline", disabled: visualState !== "Ready" || timelinePlan.totalSteps === 0, "aria-label": "시간순 보기 재생", title: "시간순 보기 재생", onClick: () => dispatchTimeline({ type: "Play" }) }, e(Play, { size: 15, "aria-hidden": true })),
          e("button", { type: "button", "data-action": "graph-reset-timeline", disabled: visualState !== "Ready" || timelineState.phase === "Idle", "aria-label": "시간순 보기 초기화", title: "시간순 보기 초기화", onClick: () => dispatchTimeline({ type: "Reset" }) }, e(RotateCcw, { size: 15, "aria-hidden": true })),
        )
      : null,
    capability.controls.camera || capability.controls.layout
      ? e("div", { className: "graph-zoom-controls" },
          capability.controls.camera
            ? e(React.Fragment, null,
                e("button", { type: "button", "data-action": "graph-zoom-in", disabled: zoomPercent >= 200 || visualState !== "Ready", "aria-label": `확대, 현재 ${zoomPercent}%`, title: "확대", onClick: () => changeZoom(Math.min(200, zoomPercent + 25)) }, e(ZoomIn, { size: 15, "aria-hidden": true })),
                e("button", { type: "button", "data-action": "graph-zoom-out", disabled: zoomPercent <= 50 || visualState !== "Ready", "aria-label": `축소, 현재 ${zoomPercent}%`, title: "축소", onClick: () => changeZoom(Math.max(50, zoomPercent - 25)) }, e(ZoomOut, { size: 15, "aria-hidden": true })),
                e("button", { type: "button", "data-action": "graph-fit-view", disabled: visualState !== "Ready", "aria-label": "화면에 맞춤", title: "화면에 맞춤", onClick: fit }, e(Maximize2, { size: 15, "aria-hidden": true })),
              )
            : null,
          capability.controls.layout
            ? e(React.Fragment, null,
                e("button", { type: "button", "data-action": "graph-reset-layout", disabled: visualState !== "Ready", "aria-label": "배치 초기화", title: "배치 초기화", onClick: resetLayout }, e(RotateCcw, { size: 15, "aria-hidden": true })),
                e("button", { type: "button", "data-action": layoutPaused ? "graph-resume-layout" : "graph-pause-layout", disabled: visualState !== "Ready", "aria-label": layoutPaused ? "자동 배치 재개" : "자동 배치 일시정지", title: layoutPaused ? "자동 배치 재개" : "자동 배치 일시정지", "aria-pressed": layoutPaused, onClick: toggleLayout }, e(layoutPaused ? Play : Pause, { size: 15, "aria-hidden": true })),
              )
            : null,
        )
      : null,
  );
}

function forcesKey(forces: TopologyRendererModel["forces"]): string {
  return forces
    ? `${forces.centerStrengthPercent}:${forces.repelStrengthPercent}:${forces.linkStrengthPercent}:${forces.linkDistancePercent}`
    : "";
}

function graphTimelinePlanKey(plan: Readonly<{
  readonly baselineNodeKeys: readonly string[];
  readonly orderedNodeKeys: readonly string[];
}>): string {
  const encode = (keys: readonly string[]) => keys.map((key) => `${key.length}:${key}`).join("|");
  return `b:${encode(plan.baselineNodeKeys)};o:${encode(plan.orderedNodeKeys)}`;
}

function graphTimelineStatus(state: GraphTimelineState): string {
  if (state.phase === "Playing") return "시간순 보기 재생 중";
  if (state.phase === "Paused") return "시간순 보기 일시정지됨";
  if (state.phase === "Completed") return "시간순 보기 완료";
  if (state.phase === "Cancelled") return "시간순 보기 취소됨";
  return "시간순 보기 준비";
}

function prefersReducedMotion(): boolean {
  return globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
}

function isEditableKeyboardTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || target.matches("input, textarea, select");
}

function createBrowserFrameScheduler(): Readonly<{
  requestFrame(callback: () => void): unknown;
  cancelFrame(handle: unknown): void;
}> {
  if (typeof globalThis.requestAnimationFrame === "function") {
    return {
      requestFrame: (callback) => globalThis.requestAnimationFrame(callback),
      cancelFrame: (handle) => globalThis.cancelAnimationFrame(handle as number),
    };
  }
  return {
    requestFrame: (callback) => globalThis.setTimeout(callback, 16),
    cancelFrame: (handle) => globalThis.clearTimeout(handle as ReturnType<typeof setTimeout>),
  };
}
