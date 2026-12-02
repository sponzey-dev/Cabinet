import assert from "node:assert/strict";
import test from "node:test";

import { applyTopologyNodeGroups, resolveTopologyNodeGroup } from "../src/topology_group_policy.ts";

const node = {
  identity: "internal-secret",
  kind: "document" as const,
  label: "제품 설계",
  breadcrumbLabel: "프로젝트",
  kindLabel: "문서",
  state: "resolved" as const,
  canNavigate: true,
  tags: ["cabinet", "지식/설계"],
};

test("group policy returns the first enabled safe match by deterministic priority", () => {
  const groups = [
    { id: "later", query: "제품", color: "blue" as const, priority: 20, enabled: true },
    { id: "disabled", query: "tag:cabinet", color: "rose" as const, priority: 0, enabled: false },
    { id: "first", query: "tag:지식", color: "teal" as const, priority: 10, enabled: true },
  ];

  assert.deepEqual(resolveTopologyNodeGroup(node, groups), { groupId: "first", color: "teal" });
  assert.deepEqual(resolveTopologyNodeGroup(node, [...groups].reverse()), { groupId: "first", color: "teal" });
});

test("group policy fails closed for invalid queries and never matches identity", () => {
  assert.equal(resolveTopologyNodeGroup(node, [
    { id: "invalid", query: "tag:bad//tag", color: "rose", priority: 0, enabled: true },
    { id: "identity", query: "internal-secret", color: "amber", priority: 1, enabled: true },
  ]), undefined);
});

test("group policy annotates display nodes without changing identity or tags", () => {
  const grouped = applyTopologyNodeGroups([node], [
    { id: "design", query: "tag:지식", color: "violet", priority: 0, enabled: true },
  ]);
  assert.equal(grouped[0]?.identity, node.identity);
  assert.deepEqual(grouped[0]?.tags, node.tags);
  assert.equal(grouped[0]?.groupColor, "violet");
});
