import { spawn } from "node:child_process";
import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";

import {
  parseMacosReleaseTag,
  runFreshUnsignedMacosRelease,
} from "./unsigned_macos_release_runner.mjs";
import { buildThirdPartyNotices } from "./third_party_notice_builder.mjs";

const args = process.argv.slice(2);
let receiptFile;
let releaseTag;
let projectRoot;
for (let index = 0; index < args.length; index += 2) {
  const [flag, value] = args.slice(index, index + 2);
  if (!value || value.startsWith("--")) throw new Error("RELEASE_ARGUMENT_INVALID");
  if (flag === "--receipt-file" && receiptFile === undefined) receiptFile = value;
  else if (flag === "--release-tag" && releaseTag === undefined) releaseTag = value;
  else if (flag === "--project-root" && projectRoot === undefined) projectRoot = resolve(value);
  else throw new Error("RELEASE_ARGUMENT_INVALID");
}
if (releaseTag !== undefined) parseMacosReleaseTag(releaseTag);
const root = projectRoot ?? dirname(fileURLToPath(new URL("../package.json", import.meta.url)));
await buildThirdPartyNotices(root);
const receipt = await runFreshUnsignedMacosRelease({
  root, releaseTag, execute: executeCommand, executeDmg: executeDmgCommand,
});
if (receiptFile !== undefined) {
  try {
    await writeFile(receiptFile, JSON.stringify({ ...receipt, dmgAppVerified: true }) + "\n", {
      flag: "wx", mode: 0o600,
    });
  } catch {
    throw new Error("RELEASE_RECEIPT_WRITE_FAILED");
  }
}
console.log(`unsigned_macos_release=passed release_label=${receipt.releaseLabel} bundle_version=${receipt.bundleVersion} target=${receipt.target} signed=${receipt.signed} dmg_app_verified=true source_fingerprint=${receipt.sourceFingerprint} source_file_count=${receipt.sourceFileCount} app_digest=${receipt.appDigest} dmg_digest=${receipt.dmgDigest}`);

function executeCommand(command) {
  return new Promise((resolve, reject) => {
    const child = spawn(command.executable, command.args, {
      cwd: command.cwd,
      stdio: "inherit",
    });
    child.once("error", reject);
    child.once("exit", (code, signal) => {
      if (code === 0) resolve();
      else reject(new Error(`RELEASE_TAURI_BUILD_FAILED code=${code ?? "none"} signal=${signal ?? "none"}`));
    });
  });
}

function executeDmgCommand(command) {
  return new Promise((resolve, reject) => {
    const child = spawn(command.executable, command.args, { stdio: "ignore" });
    child.once("error", reject);
    child.once("exit", (code, signal) => {
      if (code === 0) resolve();
      else reject(new Error(`RELEASE_DMG_COMMAND_FAILED code=${code ?? "none"} signal=${signal ?? "none"}`));
    });
  });
}
