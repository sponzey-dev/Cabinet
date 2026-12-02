import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { access, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { promisify } from "node:util";

import { PackageProbeError, packagedProcessOptions, probeUnsignedMacosPackage } from "../../../scripts/unsigned_macos_package_probe.mjs";

const fingerprint = "a".repeat(64);
const receipt = Object.freeze({
  releaseLabel: "1.0.0-rc.1", bundleVersion: "1.0.0", minimumSystemVersion: "26.0",
  target: "aarch64-apple-darwin", signed: false, dmgAppVerified: true,
  sourceFingerprint: fingerprint, sourceFileCount: 10, appDigest: fingerprint, dmgDigest: fingerprint,
});

test("packaged process timeout force-terminates a stalled synthetic app", () => {
  assert.deepEqual(packagedProcessOptions(300_000), {
    timeout: 300_000,
    maxBuffer: 2 * 1024 * 1024,
    killSignal: "SIGKILL",
  });
});

test("packaged process timeout closes a child that ignores graceful termination", async () => {
  await assert.rejects(
    promisify(execFile)(process.execPath, ["-e", "process.on('SIGTERM', () => {}); setInterval(() => {}, 1000)"], packagedProcessOptions(200)),
    (error: unknown) => Boolean(error && typeof error === "object" && "killed" in error && error.killed === true && "signal" in error && error.signal === "SIGKILL"),
  );
});

test("probe uses an explicit existing app, restart-safe synthetic profiles and separate REST profile without a build", async () => {
  const calls: Array<{ executable: string; args: string[] }> = [];
  let checks = 0;
  const result = await probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => { checks++; },
    execute: async (command: { executable: string; args: string[] }) => {
      calls.push(command);
      const [stage, profile] = command.args;
      if (stage === "--packaged-ui-smoke") {
        await mkdir(profile, { recursive: true });
        await writeFile(join(profile, "workspace-initialized"), "ok");
        return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_initial=passed\nquick_capture_inbox_workflow_verified=true\nerror_count=0\n" };
      }
      if (stage === "--packaged-ui-smoke-restart") return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_restart=passed\nattachment_restart_readback_verified=true\ncanvas_text_restart_readback_verified=true\nquick_capture_document_restart_readback_verified=true\ninbox_empty_restart_readback_verified=true\nerror_count=0\n" };
      if (stage === "--packaged-data-preservation-smoke") {
        await mkdir(profile, { recursive: true });
        await writeFile(join(profile, "shared-workspace-initialized"), "ok");
        return { exitCode: 0, stdout: "packaged_data_preservation=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true\n" };
      }
      if (stage === "--packaged-data-preservation-smoke-restart") return { exitCode: 0, stdout: "packaged_data_preservation_restart=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true\n" };
      return { exitCode: 0, stdout: "packaged_local_rest_smoke=passed fixture_fingerprint=test operations=enable,search,read,disable external_runtime_required=false\n" };
    },
  });
  assert.equal(result.status, "passed");
  assert.equal(checks, 10);
  assert.deepEqual(calls.map(call => call.args[0]), [
    "--packaged-ui-smoke", "--packaged-ui-smoke-restart",
    "--packaged-data-preservation-smoke", "--packaged-data-preservation-smoke-restart",
    "--packaged-local-rest-smoke",
  ]);
  assert.ok(calls.every(call => call.executable === "/verified/Sponzey Cabinet.app/Contents/MacOS/cabinet-desktop-shell"));
  assert.equal(calls[0].args[1], calls[1].args[1]);
  assert.equal(calls[2].args[1], calls[3].args[1]);
  assert.notEqual(calls[0].args[1], calls[2].args[1]);
  assert.notEqual(calls[2].args[1], calls[4].args[1]);
  assert.equal(JSON.stringify(result).includes(calls[0].args[1]), false);
  await assert.rejects(access(calls[0].args[1]), { code: "ENOENT" });
  await assert.rejects(access(calls[2].args[1]), { code: "ENOENT" });
  await assert.rejects(access(calls[4].args[1]), { code: "ENOENT" });
});

test("probe fails before execution on a stale receipt or failed identity guard", async () => {
  let executions = 0;
  const base = {
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg",
    execute: async () => { executions++; return { exitCode: 0, stdout: "passed" }; },
  };
  await assert.rejects(() => probeUnsignedMacosPackage({ ...base, receipt: { ...receipt, sourceFingerprint: "old" } }), probeError("PACKAGE_PROBE_RECEIPT_INVALID"));
  await assert.rejects(() => probeUnsignedMacosPackage({ ...base, receipt, verifyReceipt: async () => { throw Error("digest changed"); } }), probeError("PACKAGE_PROBE_IDENTITY_MISMATCH"));
  assert.equal(executions, 0);
});

test("probe rejects missing success marker and nonzero exit without advancing stages", async () => {
  for (const response of [{ exitCode: 0, stdout: "error_count=0\n" }, { exitCode: 1, stdout: "phase015_packaged_ui_smoke_initial=passed\n" }]) {
    let calls = 0;
    await assert.rejects(() => probeUnsignedMacosPackage({
      root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
      verifyReceipt: async () => {},
      execute: async () => { calls++; return response; },
    }), probeError("PACKAGE_PROBE_INITIAL_FAILED"));
    assert.equal(calls, 1);
  }
});

test("probe refuses restart when initial output claims success but profile is empty", async () => {
  let calls = 0;
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async () => { calls++; return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_initial=passed\nquick_capture_inbox_workflow_verified=true\nerror_count=0\n" }; },
  }), probeError("PACKAGE_PROBE_PROFILE_UNINITIALIZED"));
  assert.equal(calls, 1);
});

test("probe rejects missing restart readback and never starts REST", async () => {
  const stages: string[] = [];
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async (command: { args: string[] }) => {
      stages.push(command.args[0]);
      if (stages.length === 1) {
        await writeFile(join(command.args[1], "initialized"), "ok");
        return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_initial=passed\nquick_capture_inbox_workflow_verified=true\nerror_count=0\n" };
      }
      return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_restart=passed\nattachment_restart_readback_verified=false\ncanvas_text_restart_readback_verified=true\nquick_capture_document_restart_readback_verified=true\ninbox_empty_restart_readback_verified=true\nerror_count=0\n" };
    },
  }), probeError("PACKAGE_PROBE_RESTART_FAILED"));
  assert.deepEqual(stages, ["--packaged-ui-smoke", "--packaged-ui-smoke-restart"]);
});

test("probe rejects missing preservation restart readback before starting REST", async () => {
  const stages: string[] = [];
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async (command: { args: string[] }) => {
      const stage = command.args[0];
      stages.push(stage);
      if (stage === "--packaged-ui-smoke") {
        await mkdir(command.args[1], { recursive: true });
        await writeFile(join(command.args[1], "initialized"), "ok");
        return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_initial=passed\nquick_capture_inbox_workflow_verified=true\nerror_count=0\n" };
      }
      if (stage === "--packaged-ui-smoke-restart") return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_restart=passed\nattachment_restart_readback_verified=true\ncanvas_text_restart_readback_verified=true\nquick_capture_document_restart_readback_verified=true\ninbox_empty_restart_readback_verified=true\nerror_count=0\n" };
      if (stage === "--packaged-data-preservation-smoke") {
        await mkdir(command.args[1], { recursive: true });
        await writeFile(join(command.args[1], "initialized"), "ok");
        return { exitCode: 0, stdout: "packaged_data_preservation=passed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true\n" };
      }
      return { exitCode: 0, stdout: "packaged_data_preservation_restart=failed fixture_fingerprint=shared-attachment-delete-restore-backup-v2 delete_current_absent=true history_preserved=true shared_asset_preserved=true projection_drained=true\n" };
    },
  }), probeError("PACKAGE_PROBE_PRESERVATION_RESTART_FAILED"));
  assert.deepEqual(stages, [
    "--packaged-ui-smoke", "--packaged-ui-smoke-restart",
    "--packaged-data-preservation-smoke", "--packaged-data-preservation-smoke-restart",
  ]);
});

test("probe rejects a changed artifact after the initial smoke before restart", async () => {
  let checks = 0;
  let executions = 0;
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => { checks++; if (checks === 2) throw Error("changed"); },
    execute: async (command: { args: string[] }) => {
      executions++;
      await writeFile(join(command.args[1], "initialized"), "ok");
      return { exitCode: 0, stdout: "phase015_packaged_ui_smoke_initial=passed\nquick_capture_inbox_workflow_verified=true\nerror_count=0\n" };
    },
  }), probeError("PACKAGE_PROBE_IDENTITY_MISMATCH"));
  assert.equal(executions, 1);
});

test("probe retains only a bounded native error code when an initial process exits", async () => {
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async () => ({ exitCode: 1, stdout: "private=/Users/example/document.md\nerror_code=PHASE015_SMOKE_START_FAILED\n" }),
  }), (error: unknown) => {
    assert.ok(error instanceof PackageProbeError);
    assert.equal(error.code, "PACKAGE_PROBE_INITIAL_FAILED");
    assert.equal(error.nativeCode, "PHASE015_SMOKE_START_FAILED");
    assert.equal(error.failureKind, "PROCESS_EXIT_NONZERO");
    assert.equal(error.processExitCode, 1);
    assert.equal(JSON.stringify(error).includes("document.md"), false);
    return true;
  });
});

test("probe reports a native error from rejected process output without leaking stdout", async () => {
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async () => {
      throw Object.assign(new Error("private path"), {
        code: 1, stdout: "private=/Users/example/document.md\nerror_code=PHASE015_PACKAGED_UI_STAGE_MISMATCH\n",
      });
    },
  }), (error: unknown) => {
    assert.ok(error instanceof PackageProbeError);
    assert.equal(error.nativeCode, "PHASE015_PACKAGED_UI_STAGE_MISMATCH");
    assert.equal(error.failureKind, "PROCESS_EXIT_NONZERO");
    assert.equal(error.processExitCode, 1);
    assert.equal(JSON.stringify(error).includes("document.md"), false);
    return true;
  });
});

test("probe distinguishes a bounded process timeout from an execution failure", async () => {
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async () => { throw Object.assign(new Error("private path"), { killed: true, signal: "SIGTERM" }); },
  }), (error: unknown) => {
    assert.ok(error instanceof PackageProbeError);
    assert.equal(error.failureKind, "PROCESS_TIMEOUT");
    assert.equal(error.processExitCode, undefined);
    assert.equal(JSON.stringify(error).includes("private path"), false);
    return true;
  });
});

test("probe does not mistake output-buffer termination for a timeout", async () => {
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async () => {
      throw Object.assign(new Error("private output"), {
        code: "ERR_CHILD_PROCESS_STDIO_MAXBUFFER", killed: true, stdout: "private=/Users/example/document.md\n",
      });
    },
  }), (error: unknown) => {
    assert.ok(error instanceof PackageProbeError);
    assert.equal(error.failureKind, "PROCESS_OUTPUT_LIMIT");
    assert.equal(JSON.stringify(error).includes("document.md"), false);
    return true;
  });
});

test("probe classifies missing marker and ignores malformed native error codes", async () => {
  await assert.rejects(() => probeUnsignedMacosPackage({
    root: "/workspace/cabinet", appBundle: "/verified/Sponzey Cabinet.app", dmg: "/verified/cabinet.dmg", receipt,
    verifyReceipt: async () => {},
    execute: async () => ({ exitCode: 0, stdout: "error_code=PRIVATE/path\n" }),
  }), (error: unknown) => {
    assert.ok(error instanceof PackageProbeError);
    assert.equal(error.failureKind, "SMOKE_MARKER_MISSING");
    assert.equal(error.nativeCode, undefined);
    assert.equal(JSON.stringify(error).includes("PRIVATE/path"), false);
    return true;
  });
});

function probeError(code: string): (error: unknown) => boolean {
  return error => error instanceof PackageProbeError && error.code === code;
}
