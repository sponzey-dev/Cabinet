import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import {
  ThirdPartyNoticeError,
  buildThirdPartyNotices,
  renderThirdPartyNotices,
} from "../../../scripts/third_party_notice_builder.mjs";

test("third-party notice renderer produces a deterministic path-free full-text artifact", () => {
  const rendered = renderThirdPartyNotices({
    nodePackages: [
      { name: "zeta", version: "2.0.0", license: "MIT", texts: ["MIT TEXT"] },
      { name: "alpha", version: "1.0.0", license: "Apache-2.0", texts: ["APACHE TEXT"] },
    ],
    rustPackages: [
      { name: "beta", version: "3.0.0", license: "MIT OR Apache-2.0", texts: ["MIT TEXT", "APACHE TEXT"] },
    ],
  });

  assert.match(rendered, /^Sponzey Cabinet Third-Party Notices\n/);
  assert.ok(rendered.indexOf("npm | alpha | 1.0.0 | Apache-2.0") < rendered.indexOf("npm | zeta | 2.0.0 | MIT"));
  assert.ok(rendered.indexOf("npm | zeta | 2.0.0 | MIT") < rendered.indexOf("cargo | beta | 3.0.0 | MIT OR Apache-2.0"));
  assert.match(rendered, /APACHE TEXT/);
  assert.match(rendered, /MIT TEXT/);
  assert.equal(rendered.includes("/Users/"), false);
  assert.equal(rendered.endsWith("\n"), true);
});

test("third-party notice renderer rejects incomplete or duplicate package evidence", () => {
  assert.throws(
    () => renderThirdPartyNotices({
      nodePackages: [{ name: "alpha", version: "1.0.0", license: "MIT", texts: [] }],
      rustPackages: [],
    }),
    noticeError("THIRD_PARTY_NOTICE_TEXT_MISSING"),
  );
  assert.throws(
    () => renderThirdPartyNotices({
      nodePackages: [
        { name: "alpha", version: "1.0.0", license: "MIT", texts: ["MIT TEXT"] },
        { name: "alpha", version: "1.0.0", license: "MIT", texts: ["MIT TEXT"] },
      ],
      rustPackages: [],
    }),
    noticeError("THIRD_PARTY_NOTICE_DUPLICATE"),
  );
});

test("isolated locked packages retain their own text, filename and digest without absolute paths", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("alpha", "ALPHA COPYRIGHT\n");
  await fixture.rust("beta", "BETA COPYRIGHT\n", "LICENCE");
  const result = await fixture.build();
  const artifact = await readFile(result.outputPath, "utf8");
  assert.equal(result.nodePackageCount, 1);
  assert.equal(result.rustPackageCount, 1);
  assert.match(artifact, /===== npm \| alpha \| 1\.0\.0 \| MIT =====/);
  assert.match(artifact, /===== cargo \| beta \| 1\.0\.0 \| MIT =====/);
  assert.ok(artifact.includes(`Source: package/LICENSE\nSHA-256: ${digest("ALPHA COPYRIGHT\n")}`));
  assert.ok(artifact.includes(`Source: package/LICENCE\nSHA-256: ${digest("BETA COPYRIGHT\n")}`));
  assert.equal(artifact.includes(fixture.root), false);
  assert.equal(await readFile((await fixture.build()).outputPath, "utf8"), artifact);
});

for (const ecosystem of ["node", "rust"] as const) {
  test(`${ecosystem} missing license cannot borrow an unrelated same-license package text`, async (t) => {
    const fixture = await noticeFixture(t);
    await fixture[ecosystem]("alpha", undefined);
    await fixture[ecosystem]("unrelated", "UNRELATED COPYRIGHT");
    await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_TEXT_MISSING"));
    await assert.rejects(readFile(fixture.output), { code: "ENOENT" });
  });
}

for (const field of ["name", "version", "license"] as const) {
  test(`installed npm ${field} must match the locked package, leaving previous output untouched`, async (t) => {
    const fixture = await noticeFixture(t);
    const root = await fixture.node("alpha", "ALPHA COPYRIGHT");
    await writeFile(join(root, "package.json"), JSON.stringify({
      name: "alpha", version: "1.0.0", license: "MIT", [field]: "mismatched",
    }));
    await mkdir(join(fixture.root, "apps/desktop/resources"), { recursive: true });
    await writeFile(fixture.output, "PREVIOUS ARTIFACT");
    await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_NODE_IDENTITY_MISMATCH"));
    assert.equal(await readFile(fixture.output, "utf8"), "PREVIOUS ARTIFACT");
  });
}

test("license symlinks escaping the exact package root are rejected", async (t) => {
  const fixture = await noticeFixture(t);
  const root = await fixture.rust("alpha", undefined);
  await writeFile(join(fixture.root, "external-license"), "NOT THE PACKAGE LICENSE");
  await symlink(join(fixture.root, "external-license"), join(root, "LICENSE"));
  fixture.cargo[0].license_file = "LICENSE";
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_LICENSE_PATH_INVALID"));
});

test("lock package path traversal is rejected before reading unrelated files", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("../outside", "OUTSIDE COPYRIGHT");
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_NODE_PATH_INVALID"));
});

test("reviewed immutable upstream evidence supplies only the exact npm resolution offline", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("alpha", undefined);
  const pin = await fixture.pin("alpha", "UPSTREAM ALPHA COPYRIGHT\n");
  const artifact = await readFile((await fixture.build()).outputPath, "utf8");
  assert.ok(artifact.includes(`Source: ${pin.files[0].url}`));
  assert.ok(artifact.includes(`SHA-256: ${digest("UPSTREAM ALPHA COPYRIGHT\n")}`));
  assert.ok(artifact.includes("UPSTREAM ALPHA COPYRIGHT"));
  assert.equal(artifact.includes(fixture.root), false);
});

for (const field of ["version", "license", "integrity", "repository", "revision"] as const) {
  test(`pinned npm source rejects mismatched ${field}`, async (t) => {
    const fixture = await noticeFixture(t);
    await fixture.node("alpha", undefined);
    const pin = await fixture.pin("alpha", "UPSTREAM ALPHA COPYRIGHT");
    pin[field] = "mismatched";
    await assert.rejects(fixture.build(), (error: unknown) =>
      error instanceof ThirdPartyNoticeError && [
        "THIRD_PARTY_NOTICE_TEXT_MISSING", "THIRD_PARTY_NOTICE_SOURCE_INVALID", "THIRD_PARTY_NOTICE_SOURCE_IDENTITY_MISMATCH",
      ].includes(error.code));
    await assert.rejects(readFile(fixture.output), { code: "ENOENT" });
  });
}

test("pinned text digest mismatch and path escape fail without overwriting the output", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("alpha", undefined);
  const pin = await fixture.pin("alpha", "UPSTREAM ALPHA COPYRIGHT");
  await writeFile(join(fixture.root, "scripts/license-sources", pin.files[0].path), "TAMPERED");
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_SOURCE_DIGEST_MISMATCH"));
  pin.files[0].path = "../outside.txt";
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_SOURCE_INVALID"));
});

test("pinned Cargo source must match the installed package VCS revision", async (t) => {
  const fixture = await noticeFixture(t);
  const root = await fixture.rust("alpha", undefined);
  const pin = await fixture.pin("alpha", "UPSTREAM ALPHA COPYRIGHT");
  pin.ecosystem = "cargo";
  fixture.cargo[0].repository = pin.repository;
  await writeFile(join(root, ".cargo_vcs_info.json"), JSON.stringify({ git: { sha1: pin.revision } }));
  assert.match(await readFile((await fixture.build()).outputPath, "utf8"), /cargo \| alpha/);
  await writeFile(join(root, ".cargo_vcs_info.json"), JSON.stringify({ git: { sha1: "f".repeat(40) } }));
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_SOURCE_IDENTITY_MISMATCH"));
});

test("a package directory repository link resolves to the same pinned GitHub repository", async (t) => {
  const fixture = await noticeFixture(t);
  const root = await fixture.node("alpha", undefined);
  await fixture.pin("alpha", "UPSTREAM ALPHA COPYRIGHT");
  await writeFile(join(root, "package.json"), JSON.stringify({
    name: "alpha", version: "1.0.0", license: "MIT",
    repository: "https://github.com/example/alpha/tree/main/packages/alpha",
  }));
  assert.match(await readFile((await fixture.build()).outputPath, "utf8"), /UPSTREAM ALPHA COPYRIGHT/);
});

test("a pinned package declaration can name complete pinned standard texts", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("alpha", undefined);
  const pin = await fixture.pin("alpha", "This alpha package is under the MIT License.\n");
  pin.files[0].kind = "upstream-declaration";
  const standard = "MIT License\nCopyright <year> <holder>\nPermission is hereby granted.\n";
  await writeFile(join(fixture.root, "scripts/license-sources/standard.txt"), standard);
  pin.files.push({
    path: "standard.txt",
    url: `https://raw.githubusercontent.com/spdx/license-list-data/${"b".repeat(40)}/text/MIT.txt`,
    sha256: digest(standard), kind: "referenced-standard",
  });
  const artifact = await readFile((await fixture.build()).outputPath, "utf8");
  assert.ok(artifact.includes("This alpha package is under the MIT License."));
  assert.ok(artifact.includes("Permission is hereby granted."));
});

test("a standard text without the exact package declaration cannot satisfy missing evidence", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("alpha", undefined);
  const pin = await fixture.pin("alpha", "MIT STANDARD");
  pin.files[0].kind = "referenced-standard";
  pin.files[0].url = `https://raw.githubusercontent.com/spdx/license-list-data/${"b".repeat(40)}/text/MIT.txt`;
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_SOURCE_INVALID"));
});

test("a package declaration cannot cite a standard outside its declared expression", async (t) => {
  const fixture = await noticeFixture(t);
  await fixture.node("alpha", undefined);
  const pin = await fixture.pin("alpha", "UPSTREAM LICENSE DECLARATION");
  pin.files[0].kind = "upstream-declaration";
  await writeFile(join(fixture.root, "scripts/license-sources/standard.txt"), "ZLIB STANDARD");
  pin.files.push({
    path: "standard.txt",
    url: `https://raw.githubusercontent.com/spdx/license-list-data/${"b".repeat(40)}/text/Zlib.txt`,
    sha256: digest("ZLIB STANDARD"), kind: "referenced-standard",
  });
  await assert.rejects(fixture.build(), noticeError("THIRD_PARTY_NOTICE_SOURCE_INVALID"));
});

interface SourcePin {
  ecosystem: string; name: string; version: string; license: string;
  repository: string; revision: string; integrity: string;
  files: Array<{ path: string; url: string; sha256: string; kind: string }>;
}

async function noticeFixture(t: { after: (cleanup: () => Promise<void>) => void }) {
  const root = await mkdtemp(join(tmpdir(), "cabinet-notice-test-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const packages: Record<string, unknown> = {};
  const cargo: Array<Record<string, unknown>> = [];
  const pins: SourcePin[] = [];
  return {
    root, cargo, output: join(root, "apps/desktop/resources/THIRD_PARTY_NOTICES.txt"),
    async node(name: string, text?: string) {
      const packageRoot = join(root, "node_modules", name);
      await mkdir(packageRoot, { recursive: true });
      await writeFile(join(packageRoot, "package.json"), JSON.stringify({ name, version: "1.0.0", license: "MIT", repository: "https://github.com/example/alpha" }));
      if (text !== undefined) await writeFile(join(packageRoot, "LICENSE"), text);
      packages[`node_modules/${name}`] = { version: "1.0.0", license: "MIT", integrity: "sha512-fixture" };
      return packageRoot;
    },
    async rust(name: string, text?: string, filename = "LICENSE") {
      const packageRoot = join(root, "cargo", name);
      await mkdir(packageRoot, { recursive: true });
      if (text !== undefined) await writeFile(join(packageRoot, filename), text);
      cargo.push({ name, version: "1.0.0", license: "MIT", source: "registry+test", manifest_path: join(packageRoot, "Cargo.toml") });
      return packageRoot;
    },
    async pin(name: string, text: string) {
      const evidenceRoot = join(root, "scripts/license-sources");
      await mkdir(evidenceRoot, { recursive: true });
      await writeFile(join(evidenceRoot, "alpha.txt"), text);
      const pin: SourcePin = {
        ecosystem: "npm", name, version: "1.0.0", license: "MIT",
        repository: "https://github.com/example/alpha", revision: "a".repeat(40), integrity: "sha512-fixture",
        files: [{ path: "alpha.txt", sha256: digest(text), url: `https://raw.githubusercontent.com/example/alpha/${"a".repeat(40)}/LICENSE`, kind: "upstream-license" }],
      };
      pins.push(pin);
      return pin;
    },
    async build() {
      await writeFile(join(root, "package-lock.json"), JSON.stringify({ packages }));
      if (pins.length > 0) await writeFile(join(root, "scripts/license-sources/manifest.json"), JSON.stringify({ schemaVersion: 1, packages: pins }));
      return buildThirdPartyNotices(root, { cargoMetadata: async () => ({ packages: cargo }) });
    },
  };
}

function digest(text: string): string {
  return createHash("sha256").update(text).digest("hex");
}

function noticeError(code: string): (error: unknown) => boolean {
  return (error) => error instanceof ThirdPartyNoticeError && error.code === code;
}
