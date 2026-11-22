import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { readFile, writeFile, mkdtemp, lstat, realpath } from "node:fs/promises";
import { resolve } from "node:path";
import { verifyUnsignedMacosArtifactReceipt } from "../scripts/unsigned_macos_release_runner.mjs";

const stage = process.argv[2];
assert.ok(stage === "initial" || stage === "restart");
const receipt = JSON.parse(await readFile(".tasks/task074-focus-wait-release-receipt.json", "utf8"));
const appBundle = resolve("target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
const identity = { root: process.cwd(), appBundle, dmg: resolve("target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg"), receipt };
await verifyUnsignedMacosArtifactReceipt(identity);
const recordPath = ".tasks/task076-owned-profile.json";
let ownership;
if (stage === "initial") {
  const profile = await mkdtemp("/tmp/cabinet-assets-app-smoke.");
  const stat = await lstat(profile);
  ownership = { profile, canonical: await realpath(profile), dev: stat.dev, ino: stat.ino };
  await writeFile(recordPath, JSON.stringify(ownership) + "\n", { flag: "wx", mode: 0o600 });
} else ownership = JSON.parse(await readFile(recordPath, "utf8"));
assert.match(ownership.profile, /^\/tmp\/cabinet-assets-app-smoke\.[A-Za-z0-9]+$/);
const stat = await lstat(ownership.profile);
assert.ok(stat.isDirectory() && !stat.isSymbolicLink());
assert.equal(stat.dev, ownership.dev);
assert.equal(stat.ino, ownership.ino);
assert.equal(await realpath(ownership.profile), ownership.canonical);
assert.equal(ownership.canonical, "/private" + ownership.profile);
let result;
let processError;
try {
  result = await promisify(execFile)(appBundle + "/Contents/MacOS/cabinet-desktop-shell",
    [stage === "initial" ? "--packaged-ui-smoke" : "--packaged-ui-smoke-restart", ownership.profile],
    { timeout: 300000, maxBuffer: 2097152, killSignal: "SIGKILL" });
} catch (error) {
  processError = error;
  result = { stdout: error.stdout ?? "", stderr: error.stderr ?? "" };
}
for (const stream of ["stdout", "stderr"]) {
  await writeFile(`.tasks/task076-${stage}-${stream}.log`, result[stream], { flag: "wx", mode: 0o600 });
}
if (processError) throw processError;
const lines = result.stdout.split(/\r?\n/);
const required = stage === "initial"
  ? ["phase015_packaged_ui_smoke_initial=passed", "quick_capture_inbox_workflow_verified=true", "document_attachment_workflow_verified=true", "error_count=0"]
  : ["phase015_packaged_ui_smoke_restart=passed", "attachment_restart_readback_verified=true", "canvas_text_restart_readback_verified=true", "quick_capture_document_restart_readback_verified=true", "inbox_empty_restart_readback_verified=true", "error_count=0"];
for (const marker of required) assert.equal(lines.filter(line => line === marker).length, 1, marker);
if (stage === "initial") {
  for (const event of ["recovery_required", "retry_started", "completed"]) {
    assert.equal(result.stderr.split(/\r?\n/).filter(line => line.includes(`asset.original_delete.${event}`)).length, 1, event);
  }
}
await verifyUnsignedMacosArtifactReceipt(identity);
console.log(`actual_${stage}=passed process_exit=0 receipt_readback=passed profile_preserved=true`);
