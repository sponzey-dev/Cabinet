import { readFile } from "node:fs/promises";
import { isAbsolute } from "node:path";
import { fileURLToPath } from "node:url";
import { dirname } from "node:path";

import { PackageProbeError, probeUnsignedMacosPackage } from "./unsigned_macos_package_probe.mjs";

const root = dirname(fileURLToPath(new URL("../package.json", import.meta.url)));
const args = process.argv.slice(2);
if (args.length !== 6 || args[0] !== "--receipt" || args[2] !== "--app" || args[4] !== "--dmg"
  || ![args[1], args[3], args[5]].every(value => typeof value === "string" && isAbsolute(value))) {
  console.error("package_probe=failed error_code=PACKAGE_PROBE_ARGUMENT_INVALID");
  process.exitCode = 1;
} else {
  try {
    const receipt = JSON.parse(await readFile(args[1], "utf8"));
    const result = await probeUnsignedMacosPackage({ root, appBundle: args[3], dmg: args[5], receipt });
    console.log(`package_probe=${result.status} source_fingerprint=${result.sourceFingerprint} app_digest=${result.appDigest} dmg_digest=${result.dmgDigest} stages=${result.stages}`);
  } catch (error) {
    const probeError = error instanceof PackageProbeError ? error : undefined;
    const safeCode = /^PACKAGE_PROBE_[A-Z_]+$/.test(probeError?.code ?? "") ? probeError.code : "PACKAGE_PROBE_FAILED";
    const failureKind = /^(PROCESS_TIMEOUT|PROCESS_OUTPUT_LIMIT|PROCESS_EXIT_NONZERO|PROCESS_EXEC_FAILED|PROCESS_RESULT_INVALID|SMOKE_MARKER_MISSING)$/.test(probeError?.failureKind ?? "")
      ? ` failure_kind=${probeError.failureKind}` : "";
    const nativeCode = /^[A-Z][A-Z0-9_]{2,79}$/.test(probeError?.nativeCode ?? "")
      ? ` native_error_code=${probeError.nativeCode}` : "";
    const processExitCode = Number.isInteger(probeError?.processExitCode) && probeError.processExitCode >= 0 && probeError.processExitCode <= 255
      ? ` process_exit_code=${probeError.processExitCode}` : "";
    console.error(`package_probe=failed error_code=${safeCode}${failureKind}${processExitCode}${nativeCode}`);
    process.exitCode = 1;
  }
}
