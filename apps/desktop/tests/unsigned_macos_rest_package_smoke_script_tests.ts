import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import test from "node:test";

const scriptPath = fileURLToPath(new URL("../../../scripts/run_unsigned_macos_rest_package_smoke.sh", import.meta.url));

test("packaged local REST smoke builds a fresh target-qualified unsigned app before probing it", async () => {
  const script = await readFile(scriptPath, "utf8");

  assert.match(script, /node scripts\/build_unsigned_macos_release\.mjs/);
  assert.match(script, /target\/aarch64-apple-darwin\/release\/bundle\/macos\/Sponzey Cabinet\.app/);
  assert.match(script, /target\/aarch64-apple-darwin\/release\/cabinet-desktop-shell/);
  assert.match(script, /--packaged-local-rest-smoke "\$smoke_profile"/);
  assert.match(script, /packaged_local_rest_package_receipt package_target=aarch64-apple-darwin signed=false/);
  assert.doesNotMatch(script, /target\/release/);
  assert.doesNotMatch(script, /source_fingerprint/);
  assert.doesNotMatch(script, /\bfind\b/);
});
