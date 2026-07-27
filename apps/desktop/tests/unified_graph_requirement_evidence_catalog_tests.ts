import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";

import { auditRequirementEvidenceMappings } from "../src/requirement_evidence_mapping_contract.ts";
import {
  createUnifiedGraphRequirementEvidenceMappings,
  createUnifiedGraphRequirementIds,
  unifiedGraphAggregateRequirementIds,
} from "../src/unified_graph_requirement_evidence_catalog.ts";

test("unified Graph plan evidence maps every automatic acceptance criterion to current evidence", async () => {
  const result = auditRequirementEvidenceMappings({
    expectedRequirementIds: createUnifiedGraphRequirementIds(),
    mappings: createUnifiedGraphRequirementEvidenceMappings(),
    inventory: await currentTypeScriptTestInventory(),
    allowedAggregateRequirementIds: unifiedGraphAggregateRequirementIds(),
  });

  assert.equal(result.state, "Passed");
  assert.equal(result.requirementCount, 26);
  assert.equal(result.verifiedCount, 26);
  assert.equal(result.missingCount, 0);
  assert.equal(result.staleCount, 0);
});

test("unified Graph package evidence is limited to current packaged and scale gates", () => {
  const aggregate = createUnifiedGraphRequirementEvidenceMappings()
    .filter((mapping) => mapping.evidenceClass === "package" || mapping.evidenceClass === "benchmark");

  assert.deepEqual(aggregate.map((mapping) => mapping.requirementId), ["GRAPH-042", "GRAPH-043"]);
  assert.deepEqual(aggregate.map((mapping) => mapping.source), [
    "current.package.initial-restart",
    "current.package.scale-1k-5k-10k",
  ]);
});

async function currentTypeScriptTestInventory() {
  const directory = join(process.cwd(), "apps/desktop/tests");
  const inventory: { source: string; testName: string }[] = [];
  for (const file of (await readdir(directory)).filter((candidate) => candidate.endsWith(".ts")).sort()) {
    const content = await readFile(join(directory, file), "utf8");
    for (const match of content.matchAll(/test\("([^"]+)"/gu)) {
      inventory.push({ source: `apps/desktop/tests/${file}`, testName: match[1] });
    }
  }
  return inventory;
}
