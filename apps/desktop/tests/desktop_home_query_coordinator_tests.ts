import assert from "node:assert/strict";
import test from "node:test";
import { readFile } from "node:fs/promises";
import { createPersonalWorkspaceHomeModel, createPersonalWorkspaceHomeModelFromResult, createPersonalWorkspaceHomeFailedModel } from "@sponzey-cabinet/ui";
import { createPersonalLocalDesktopCapabilityProfile } from "@sponzey-cabinet/client-core";
import { createDesktopHomeQueryCoordinator, createDesktopHomeLoadingModel } from "../src/desktop_home_query_coordinator.ts";

const profile = createPersonalLocalDesktopCapabilityProfile();
const model = (title: string) => createPersonalWorkspaceHomeModelFromResult(profile, {
  workspaceId: "workspace-1", state: "Ready", healthStatus: "Healthy", backupStatus: "Fresh",
  recentDocuments: [{ documentId: "synthetic-doc", title, path: "synthetic.md" }],
  favorites: [], tags: [], recentChanges: [], unfinishedItems: [],
});
function deferred<T>() {
  let resolve!: (value: T) => void; let reject!: (error: unknown) => void;
  const promise = new Promise<T>((done, fail) => { resolve = done; reject = fail; });
  return { promise, resolve, reject };
}
function fixture() {
  const pending = [deferred<ReturnType<typeof model>>(), deferred<ReturnType<typeof model>>()];
  const applied: ReturnType<typeof model>[] = []; let index = 0;
  const coordinator = createDesktopHomeQueryCoordinator({ load: () => pending[index++].promise,
    publish: value => applied.push(value), failed: () => createPersonalWorkspaceHomeFailedModel(profile, "COMMAND_BRIDGE_FAILED", true) });
  return { pending, applied, coordinator };
}

test("a delayed background Home response cannot replace the newer current title or recent list", async () => {
  const { pending, applied, coordinator } = fixture();
  const old = coordinator.refresh(); const latest = coordinator.refresh();
  pending[1].resolve(model("최신 제목")); assert.equal(await latest, "Applied");
  pending[0].resolve(model("이전 제목")); assert.equal(await old, "Superseded");
  assert.deepEqual(applied.map(value => value.recentDocuments[0].title), ["최신 제목"]);
});

test("a late foreground result cannot overwrite a newer background refresh even when its route remains active", async () => {
  const { pending, applied, coordinator } = fixture();
  const foreground = coordinator.refresh(() => true); const background = coordinator.refresh();
  pending[1].resolve(model("저장 후 목록")); await background;
  pending[0].resolve(model("저장 전 목록")); assert.equal(await foreground, "Superseded");
  assert.deepEqual(applied.map(value => value.recentDocuments[0].title), ["저장 후 목록"]);
});

test("an old rejected query cannot replace a newer successful list with an error", async () => {
  const { pending, applied, coordinator } = fixture();
  const old = coordinator.refresh(); const latest = coordinator.refresh();
  pending[1].resolve(model("새 목록")); await latest;
  pending[0].reject(new Error("private raw failure")); assert.equal(await old, "Superseded");
  assert.equal(applied.length, 1); assert.equal(applied[0].displayState, "Ready");
});

test("route-invalid foreground results are rejected while current background refresh still applies", async () => {
  const { pending, applied, coordinator } = fixture();
  const foreground = coordinator.refresh(() => false);
  pending[0].resolve(model("다른 경로의 결과")); assert.equal(await foreground, "Superseded");
  const background = coordinator.refresh(); pending[1].resolve(model("경로 공통 목록"));
  assert.equal(await background, "Applied"); assert.equal(applied[0].recentDocuments[0].title, "경로 공통 목록");
});

test("a current rejected query publishes only its mapped failure model", async () => {
  const { pending, applied, coordinator } = fixture();
  const current = coordinator.refresh(); pending[0].reject(new Error("private raw failure"));
  assert.equal(await current, "Applied"); assert.equal(applied.length, 1); assert.equal(applied[0].displayState, "Failed");
  assert.equal(applied[0].error?.code, "COMMAND_BRIDGE_FAILED");
  assert.ok(!JSON.stringify(applied).includes("private raw failure"));
});

test("an older result stays unpublished while a newer admitted query is still pending", async () => {
  const { pending, applied, coordinator } = fixture();
  const old = coordinator.refresh(); const latest = coordinator.refresh();
  pending[0].resolve(model("이전 응답")); assert.equal(await old, "Superseded"); assert.equal(applied.length, 0);
  pending[1].resolve(model("마지막 응답")); assert.equal(await latest, "Applied");
  assert.deepEqual(applied.map(value => value.recentDocuments[0].title), ["마지막 응답"]);
});

test("root foreground and background Home reads share one coordinator and keep the route epoch guard", async () => {
  const source = await readFile(new URL("../src/desktop_entry.ts", import.meta.url), "utf8");
  const start = source.indexOf("const loadHome = useCallback"); const end = source.indexOf("const loadNavigator", start);
  assert.ok(start > 0 && end > start); const flow = source.slice(start, end);
  assert.ok(flow.includes("homeQueryCoordinator.refresh()"));
  assert.ok(flow.includes("homeQueryCoordinator.refresh(() => canApplyDesktopRouteQuery"));
  assert.ok(!flow.includes("loadDesktopWorkspaceHome("));
  assert.ok(flow.includes("createDesktopHomeLoadingModel(current,"));
});

test("foreground Loading preserves the root recent list while retaining loading command policy", () => {
  const current = model("현재 최근 문서");
  const loading = createPersonalWorkspaceHomeModel({ profile, healthState: "Loading" });
  const next = createDesktopHomeLoadingModel(current, loading);
  assert.equal(next.displayState, "Loading"); assert.equal(next.recentDocuments, current.recentDocuments);
  assert.equal(next.workspaceId, current.workspaceId); assert.equal(next.health, loading.health);
  assert.equal(next.commandActions, loading.commandActions); assert.equal(current.displayState, "Ready");
});
