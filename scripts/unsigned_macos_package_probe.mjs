import { execFile } from "node:child_process";
import { mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { verifyUnsignedMacosArtifactReceipt } from "./unsigned_macos_release_runner.mjs";

const executeFile = promisify(execFile);
const EXECUTABLE_PATH = "Contents/MacOS/cabinet-desktop-shell";
const STAGES = Object.freeze([
  { flag: "--packaged-ui-smoke", label: "INITIAL", profile: "ui", timeoutMs: 300_000 },
  { flag: "--packaged-ui-smoke-restart", label: "RESTART", profile: "ui", timeoutMs: 300_000 },
  { flag: "--packaged-data-preservation-smoke", label: "PRESERVATION", profile: "preservation", timeoutMs: 300_000 },
  { flag: "--packaged-data-preservation-smoke-restart", label: "PRESERVATION_RESTART", profile: "preservation", timeoutMs: 120_000 },
  { flag: "--packaged-local-rest-smoke", label: "REST", profile: "rest", timeoutMs: 120_000 },
]);

/** Stable probe failure with optional bounded process diagnostics; raw output,
 * profile paths and document data are never attached to this public error. */
export class PackageProbeError extends Error {
  constructor(code, { nativeCode, failureKind, processExitCode } = {}) {
    super(code);
    this.code = code;
    if (nativeCode) this.nativeCode = nativeCode;
    if (failureKind) this.failureKind = failureKind;
    if (Number.isInteger(processExitCode) && processExitCode >= 0 && processExitCode <= 255) {
      this.processExitCode = processExitCode;
    }
  }
}

/** Runs the existing bundle without a build, using one UI profile across
 * initial/restart and an independent REST profile. The injected boundaries
 * keep process output and profile paths out of the returned receipt. */
export async function probeUnsignedMacosPackage({
  root, appBundle, dmg, receipt,
  verifyReceipt = verifyUnsignedMacosArtifactReceipt,
  execute = executePackagedCommand,
}) {
  if (!receipt || receipt.dmgAppVerified !== true
    || !Number.isSafeInteger(receipt.sourceFileCount) || receipt.sourceFileCount < 1
    || ![receipt.sourceFingerprint, receipt.appDigest, receipt.dmgDigest].every(value =>
      typeof value === "string" && /^[a-f0-9]{64}$/.test(value))) {
    fail("PACKAGE_PROBE_RECEIPT_INVALID");
  }
  if (typeof root !== "string" || typeof appBundle !== "string" || typeof dmg !== "string"
    || typeof verifyReceipt !== "function" || typeof execute !== "function") {
    fail("PACKAGE_PROBE_ARGUMENT_INVALID");
  }
  const uiProfile = await mkdtemp(join(tmpdir(), "cabinet-package-ui-"));
  let preservationProfile;
  let restProfile;
  try {
    preservationProfile = await mkdtemp(join(tmpdir(), "cabinet-package-preservation-"));
    restProfile = await mkdtemp(join(tmpdir(), "cabinet-package-rest-"));
    for (const stage of STAGES) {
      const identity = { root, appBundle, dmg, receipt };
      await verify(identity, verifyReceipt);
      const profile = stage.profile === "ui" ? uiProfile
        : stage.profile === "preservation" ? preservationProfile : restProfile;
      let outcome;
      try {
        outcome = await execute({
          executable: join(appBundle, EXECUTABLE_PATH),
          args: [stage.flag, profile],
          timeoutMs: stage.timeoutMs,
        });
      } catch (error) {
        fail(`PACKAGE_PROBE_${stage.label}_FAILED`, {
          nativeCode: nativeErrorCode(error?.stdout),
          failureKind: error?.code === "ERR_CHILD_PROCESS_STDIO_MAXBUFFER" ? "PROCESS_OUTPUT_LIMIT"
            : error?.killed === true ? "PROCESS_TIMEOUT"
            : Number.isInteger(error?.code) ? "PROCESS_EXIT_NONZERO" : "PROCESS_EXEC_FAILED",
          processExitCode: error?.code,
        });
      }
      if (outcome?.exitCode !== 0 || typeof outcome.stdout !== "string" || !validStageOutput(stage.label, outcome.stdout)) {
        fail(`PACKAGE_PROBE_${stage.label}_FAILED`, {
          nativeCode: nativeErrorCode(outcome?.stdout),
          failureKind: outcome?.exitCode !== 0 ? "PROCESS_EXIT_NONZERO"
            : typeof outcome.stdout !== "string" ? "PROCESS_RESULT_INVALID" : "SMOKE_MARKER_MISSING",
          processExitCode: outcome?.exitCode,
        });
      }
      if (stage.label === "INITIAL" && (await readdir(uiProfile)).length === 0) {
        fail("PACKAGE_PROBE_PROFILE_UNINITIALIZED");
      }
      if (stage.label === "PRESERVATION" && (await readdir(preservationProfile)).length === 0) {
        fail("PACKAGE_PROBE_PRESERVATION_PROFILE_UNINITIALIZED");
      }
      await verify(identity, verifyReceipt);
    }
    return Object.freeze({ status: "passed", sourceFingerprint: receipt.sourceFingerprint,
      appDigest: receipt.appDigest, dmgDigest: receipt.dmgDigest,
      stages: "initial,restart,preservation,preservation_restart,rest" });
  } finally {
    await rm(uiProfile, { recursive: true, force: true });
    if (preservationProfile) await rm(preservationProfile, { recursive: true, force: true });
    if (restProfile) await rm(restProfile, { recursive: true, force: true });
  }
}

async function verify(identity, verifyReceipt) {
  try {
    await verifyReceipt(identity);
  } catch {
    fail("PACKAGE_PROBE_IDENTITY_MISMATCH");
  }
}

function validStageOutput(stage, output) {
  const lines = output.split(/\r?\n/);
  const exact = value => lines.filter(line => line === value).length === 1;
  if (stage === "INITIAL") return exact("phase015_packaged_ui_smoke_initial=passed")
    && exact("quick_capture_inbox_workflow_verified=true") && exact("error_count=0");
  if (stage === "RESTART") return exact("phase015_packaged_ui_smoke_restart=passed")
    && exact("attachment_restart_readback_verified=true")
    && exact("canvas_text_restart_readback_verified=true")
    && exact("quick_capture_document_restart_readback_verified=true")
    && exact("inbox_empty_restart_readback_verified=true") && exact("error_count=0");
  if (stage === "PRESERVATION") return exact("packaged_data_preservation=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true");
  if (stage === "PRESERVATION_RESTART") return exact("packaged_data_preservation_restart=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true");
  return lines.filter(line => /^packaged_local_rest_smoke=passed fixture_fingerprint=[a-zA-Z0-9-]+ operations=enable,search,read,disable external_runtime_required=false$/.test(line)).length === 1;
}

function nativeErrorCode(stdout) {
  if (typeof stdout !== "string") return undefined;
  const codes = stdout.split(/\r?\n/).flatMap(line => {
    const direct = /^error_code=([A-Z][A-Z0-9_]{2,79})$/.exec(line);
    if (direct) return [direct[1]];
    const rest = /^packaged_local_rest_smoke=failed fixture_fingerprint=[a-zA-Z0-9-]+ error_code=([A-Z][A-Z0-9_]{2,79})$/.exec(line);
    return rest ? [rest[1]] : [];
  });
  return codes.length === 1 ? codes[0] : undefined;
}

async function executePackagedCommand(command) {
  const { stdout } = await executeFile(command.executable, command.args, packagedProcessOptions(command.timeoutMs));
  return { exitCode: 0, stdout };
}

/** Applies a hard timeout to only the explicitly launched synthetic-profile
 * app, so a GUI event loop that ignores SIGTERM cannot keep the probe open. */
export function packagedProcessOptions(timeoutMs) {
  return Object.freeze({ timeout: timeoutMs, maxBuffer: 2 * 1024 * 1024, killSignal: "SIGKILL" });
}

function fail(code, details) {
  throw new PackageProbeError(code, details);
}
