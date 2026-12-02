import assert from "node:assert/strict";
import test from "node:test";

import {
  addDesktopDocumentTreeGroup,
  assignDesktopDocumentTreeGroup,
  createDefaultDesktopDocumentTreePreference,
  loadDesktopDocumentTreePreference,
  removeDesktopDocumentTreeGroup,
  saveDesktopDocumentTreePreference,
  type DesktopDocumentTreeStorage,
} from "../src/desktop_document_tree_preference.ts";

class MemoryStorage implements DesktopDocumentTreeStorage {
  value: string | null = null;
  getItem(): string | null { return this.value; }
  setItem(_key: string, value: string): void { this.value = value; }
}

test("document tree preferences retain explicit group assignments and leave other documents at root", () => {
  const grouped = addDesktopDocumentTreeGroup(createDefaultDesktopDocumentTreePreference(), { id: "group-projects", label: "프로젝트" });
  const assigned = assignDesktopDocumentTreeGroup(grouped, "document-1", "group-projects");
  assert.deepEqual(assigned.groups, [{ id: "group-projects", label: "프로젝트" }]);
  assert.deepEqual(assigned.documentGroupIds, { "document-1": "group-projects" });
  assert.equal(assigned.documentGroupIds["document-2"], undefined);
});

test("deleting a document tree group returns its documents to root", () => {
  const grouped = addDesktopDocumentTreeGroup(createDefaultDesktopDocumentTreePreference(), { id: "group-reading", label: "읽을거리" });
  const assigned = assignDesktopDocumentTreeGroup(grouped, "document-1", "group-reading");
  const removed = removeDesktopDocumentTreeGroup(assigned, "group-reading");
  assert.deepEqual(removed.groups, []);
  assert.deepEqual(removed.documentGroupIds, {});
});

test("document tree preferences support nested groups and preserve children when a parent is deleted", () => {
  const rootGroup = addDesktopDocumentTreeGroup(
    createDefaultDesktopDocumentTreePreference(),
    { id: "group-projects", label: "프로젝트" },
  );
  const nestedGroup = addDesktopDocumentTreeGroup(
    rootGroup,
    { id: "group-cabinetx", label: "Cabinet", parentId: "group-projects" },
  );
  const assignedToParent = assignDesktopDocumentTreeGroup(nestedGroup, "document-parent", "group-projects");
  const assignedToChild = assignDesktopDocumentTreeGroup(assignedToParent, "document-child", "group-cabinetx");

  assert.deepEqual(assignedToChild.groups, [
    { id: "group-projects", label: "프로젝트" },
    { id: "group-cabinetx", label: "Cabinet", parentId: "group-projects" },
  ]);

  const removed = removeDesktopDocumentTreeGroup(assignedToChild, "group-projects");
  assert.deepEqual(removed.groups, [{ id: "group-cabinetx", label: "Cabinet" }]);
  assert.deepEqual(removed.documentGroupIds, { "document-child": "group-cabinetx" });
});

test("document tree preferences reject missing parents and duplicate sibling labels", () => {
  const rootGroup = addDesktopDocumentTreeGroup(
    createDefaultDesktopDocumentTreePreference(),
    { id: "group-projects", label: "프로젝트" },
  );
  const missingParent = addDesktopDocumentTreeGroup(
    rootGroup,
    { id: "group-orphanxx", label: "고아", parentId: "group-missingx" },
  );
  const duplicateSibling = addDesktopDocumentTreeGroup(
    rootGroup,
    { id: "group-duplicate", label: "프로젝트" },
  );
  assert.equal(missingParent, rootGroup);
  assert.equal(duplicateSibling, rootGroup);
});

test("document tree preferences tolerate invalid persisted values", () => {
  const storage = new MemoryStorage();
  storage.value = '{"schemaVersion":1,"groups":[{"id":"group-validxxx","label":"프로젝트"},{"id":"bad","label":"/"}],"documentGroupIds":{"document-1":"group-validxxx","document-2":"bad"}}';
  assert.deepEqual(loadDesktopDocumentTreePreference(storage), {
    schemaVersion: 1,
    groups: [{ id: "group-validxxx", label: "프로젝트" }],
    documentGroupIds: { "document-1": "group-validxxx" },
  });
  saveDesktopDocumentTreePreference(storage, createDefaultDesktopDocumentTreePreference());
  assert.deepEqual(loadDesktopDocumentTreePreference(storage), createDefaultDesktopDocumentTreePreference());
});

test("document tree preferences restore valid nested groups from local storage", () => {
  const storage = new MemoryStorage();
  storage.value = '{"schemaVersion":1,"groups":[{"id":"group-projects","label":"프로젝트"},{"id":"group-cabinetx","label":"Cabinet","parentId":"group-projects"}],"documentGroupIds":{"document-1":"group-cabinetx"}}';
  assert.deepEqual(loadDesktopDocumentTreePreference(storage), {
    schemaVersion: 1,
    groups: [
      { id: "group-projects", label: "프로젝트" },
      { id: "group-cabinetx", label: "Cabinet", parentId: "group-projects" },
    ],
    documentGroupIds: { "document-1": "group-cabinetx" },
  });
});
