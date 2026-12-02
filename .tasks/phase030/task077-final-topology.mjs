import assert from "node:assert/strict";
import { readFile, mkdtemp, lstat, realpath, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { verifyUnsignedMacosArtifactReceipt } from "../scripts/unsigned_macos_release_runner.mjs";

const receipt = JSON.parse(await readFile(".tasks/task077-final-release-receipt.json", "utf8"));
const appBundle = resolve("target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
const identity = { root: process.cwd(), appBundle, dmg: resolve("target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg"), receipt };
await verifyUnsignedMacosArtifactReceipt(identity);
const profile = await mkdtemp("/tmp/cabinet-topology-scale-smoke.");
const stat = await lstat(profile);
const ownership = { profile, canonical: await realpath(profile), dev: stat.dev, ino: stat.ino };
await writeFile(".tasks/task077-topology-owned-profile.json", JSON.stringify(ownership) + "\n", { flag: "wx", mode: 0o600 });
const { stdout } = await promisify(execFile)(appBundle + "/Contents/MacOS/cabinet-desktop-shell",
  ["--packaged-ui-scale-smoke", profile, receipt.sourceFingerprint, receipt.appDigest],
  { timeout: 300000, maxBuffer: 2097152, killSignal: "SIGKILL" });
console.log(stdout);
const lines = stdout.split(/\r?\n/);
for (const marker of ["topology_scale_budget=passed", "profile_count=3", "finding_count=0", "source_fingerprint=" + receipt.sourceFingerprint, "app_fingerprint=" + receipt.appDigest]) {
  assert.equal(lines.filter(line => line === marker).length, 1, marker);
}
await verifyUnsignedMacosArtifactReceipt(identity);
const after = await lstat(profile);
assert.ok(after.isDirectory() && !after.isSymbolicLink());
assert.equal(after.dev, ownership.dev);
assert.equal(after.ino, ownership.ino);
assert.equal(await realpath(profile), "/private" + profile);
await rm(profile, { recursive: true });
await assert.rejects(lstat(profile), error => error.code === "ENOENT");
console.log("topology_process_exit=0 post_receipt=passed profile_cleanup=passed");
