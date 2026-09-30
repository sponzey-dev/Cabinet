import assert from "node:assert/strict";
import { access, chmod, cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

import {
  ReleaseBuildError,
  collectReleaseInputFingerprint,
  createUnsignedMacosTauriBuildCommand,
  runFreshUnsignedMacosRelease,
  verifyUnsignedMacosArtifactReceipt,
  verifyUnsignedMacosDmgAppIdentity,
} from "../../../scripts/unsigned_macos_release_runner.mjs";

test("unsigned macOS release command uses only the project-local Tauri CLI and requested bundle contract", () => {
  const command = createUnsignedMacosTauriBuildCommand("/workspace/cabinet");

  assert.equal(command.executable, "/workspace/cabinet/node_modules/.bin/tauri");
  assert.equal(command.cwd, "/workspace/cabinet/apps/desktop");
  assert.deepEqual(command.args, [
    "build",
    "--config", "src-tauri/tauri.conf.json",
    "--target", "aarch64-apple-darwin",
    "--bundles", "app,dmg",
    "--no-sign",
    "--ci",
  ]);
});

test("fresh release runner removes stale bundles and rejects a command that produces no replacement", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const staleApp = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const staleDmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/stale.dmg");
  await writeReleaseInputs(root);
  await writeArtifact(staleApp, staleDmg);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => {
          await assert.rejects(() => access(staleApp));
          await assert.rejects(() => access(staleDmg));
        },
      }),
      releaseError("RELEASE_APP_BUNDLE_MISSING"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("fresh release runner issues a path-free receipt only after new app and DMG artifacts exist", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    const receipt = await runFreshUnsignedMacosRelease({
      root,
      execute: async (command) => {
        assert.equal(command.cwd, join(root, "apps/desktop"));
        await writeArtifact(appBundle, dmg);
      },
    });

    assert.deepEqual(Object.keys(receipt).sort(), [
      "appDigest",
      "bundleVersion",
      "dmgDigest",
      "minimumSystemVersion",
      "releaseLabel",
      "signed",
      "sourceFileCount",
      "sourceFingerprint",
      "target",
    ]);
    assert.equal(receipt.releaseLabel, "1.0.0-rc.1");
    assert.equal(receipt.bundleVersion, "1.0.0");
    assert.equal(receipt.minimumSystemVersion, "26.0");
    assert.equal(receipt.target, "aarch64-apple-darwin");
    assert.equal(receipt.signed, false);
    assert.match(receipt.appDigest, /^[a-f0-9]{64}$/);
    assert.match(receipt.dmgDigest, /^[a-f0-9]{64}$/);
    assert.match(receipt.sourceFingerprint, /^[a-f0-9]{64}$/);
    assert.equal(receipt.sourceFileCount, 10);
    assert.equal(JSON.stringify(receipt).includes(root), false);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("read-only receipt verification rejects changed source, app or DMG", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-receipt-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  const executable = join(appBundle, "Contents/MacOS/cabinet-desktop-shell");
  await writeReleaseInputs(root);
  try {
    const built = await runFreshUnsignedMacosRelease({ root, execute: async () => writeArtifact(appBundle, dmg) });
    const receipt = { ...built, dmgAppVerified: true };
    const verify = () => verifyUnsignedMacosArtifactReceipt({ root, appBundle, dmg, receipt });
    await verify();
    await writeFile(executable, Buffer.concat([await readFile(executable), Buffer.from("tampered")]));
    await assert.rejects(verify, releaseError("RELEASE_RECEIPT_MISMATCH"));
    await writeFile(executable, fixtureArm64MachO());
    await writeFile(dmg, "different dmg");
    await assert.rejects(verify, releaseError("RELEASE_RECEIPT_MISMATCH"));
    await writeFile(dmg, "fresh dmg");
    await writeFile(join(root, "apps/desktop/src/desktop_entry.ts"), "changed source");
    await assert.rejects(verify, releaseError("RELEASE_RECEIPT_MISMATCH"));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

for (const change of ["content", "file-list"] as const) {
  test(`fresh release rejects ${change} changes made during the build`, async () => {
    const root = await mkdtemp(join(tmpdir(), "cabinet-release-drift-"));
    const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
    const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
    await writeReleaseInputs(root);
    try {
      await assert.rejects(() => runFreshUnsignedMacosRelease({
        root,
        execute: async () => {
          await writeArtifact(appBundle, dmg);
          if (change === "content") {
            await writeFile(join(root, "apps/desktop/src/desktop_entry.ts"), "changed during build");
          } else {
            await writeFixtureFile(join(root, "scripts/new_release_input.mjs"), "export {};\n");
          }
        },
      }), releaseError("RELEASE_SOURCE_CHANGED_DURING_BUILD"));
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
}

test("fresh release runner rejects generated bundle metadata that conflicts with the RC contract", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => writeArtifact(appBundle, dmg, bundleInfo({ version: "0.1.0" })),
      }),
      releaseError("RELEASE_BUNDLE_VERSION_INVALID"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("fresh release runner rejects a bundle that carries a code-signature directory", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => {
          await writeArtifact(appBundle, dmg);
          await mkdir(join(appBundle, "Contents/_CodeSignature"), { recursive: true });
        },
      }),
      releaseError("RELEASE_BUNDLE_SIGNED"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("fresh release runner rejects a bundle without the approved third-party notices", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => writeArtifact(appBundle, dmg, bundleInfo(), { includeNotices: false }),
      }),
      releaseError("RELEASE_PACKAGE_NOTICES_MISSING"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("fresh release runner rejects a bundle without the approved macOS icon payload", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => writeArtifact(appBundle, dmg, bundleInfo(), { includeIcon: false }),
      }),
      releaseError("RELEASE_PACKAGE_ICON_MISSING"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

for (const invalid of ["plain-text", "wrong-architecture"] as const) {
  test(`fresh release rejects ${invalid} executable bytes`, async () => {
    const root = await mkdtemp(join(tmpdir(), "cabinet-release-binary-"));
    const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
    const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
    await writeReleaseInputs(root);
    try {
      await assert.rejects(() => runFreshUnsignedMacosRelease({ root, execute: async () => {
        await writeArtifact(appBundle, dmg);
        const executable = join(appBundle, "Contents/MacOS/cabinet-desktop-shell");
        if (invalid === "plain-text") await writeFile(executable, "not a Mach-O binary");
        else {
          const binary = fixtureArm64MachO();
          binary.writeUInt32LE(0x01000007, 4);
          await writeFile(executable, binary);
        }
      } }), releaseError(invalid === "plain-text" ? "RELEASE_EXECUTABLE_FORMAT_INVALID" : "RELEASE_EXECUTABLE_ARCH_INVALID"));
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
}

for (const invalid of ["malformed", "different"] as const) {
  test(`fresh release rejects ${invalid} bundle icon bytes`, async () => {
    const root = await mkdtemp(join(tmpdir(), "cabinet-release-icon-"));
    const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
    const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
    await writeReleaseInputs(root);
    try {
      await assert.rejects(() => runFreshUnsignedMacosRelease({ root, execute: async () => {
        await writeArtifact(appBundle, dmg);
        const bundledIcon = join(appBundle, "Contents/Resources/sponzey-cabinet-icon-v1.icns");
        if (invalid === "malformed") await writeFile(bundledIcon, "not an icns file");
        else {
          const otherIcon = fixtureIcon();
          otherIcon[otherIcon.length - 1] ^= 1;
          await writeFile(bundledIcon, otherIcon);
        }
      } }), releaseError(invalid === "malformed" ? "RELEASE_PACKAGE_ICON_INVALID" : "RELEASE_PACKAGE_ICON_MISMATCH"));
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
}

test("fresh release runner rejects a malformed third-party notice payload", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => {
          await writeArtifact(appBundle, dmg);
          await writeFile(join(appBundle, "Contents/Resources/THIRD_PARTY_NOTICES.txt"), "not approved\n");
        },
      }),
      releaseError("RELEASE_PACKAGE_NOTICES_INVALID"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("fresh release rejects a notice with the right header and a different body", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-notice-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);
  try {
    await assert.rejects(() => runFreshUnsignedMacosRelease({ root, execute: async () => {
      await writeArtifact(appBundle, dmg);
      await writeFile(join(appBundle, "Contents/Resources/THIRD_PARTY_NOTICES.txt"),
        "Sponzey Cabinet Third-Party Notices\nsubstituted body\n");
    } }), releaseError("RELEASE_PACKAGE_NOTICES_MISMATCH"));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

for (const invalid of ["missing", "malformed"] as const) {
  test(`fresh release rejects ${invalid} generated notice input`, async () => {
    const root = await mkdtemp(join(tmpdir(), "cabinet-release-notice-input-"));
    const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
    const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
    await writeReleaseInputs(root);
    const input = join(root, "apps/desktop/resources/THIRD_PARTY_NOTICES.txt");
    if (invalid === "missing") await rm(input);
    else await writeFile(input, "not a generated notice\n");
    try {
      await assert.rejects(() => runFreshUnsignedMacosRelease({
        root, execute: async () => writeArtifact(appBundle, dmg),
      }), releaseError(invalid === "missing" ? "RELEASE_NOTICE_SOURCE_MISSING" : "RELEASE_NOTICE_SOURCE_INVALID"));
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
}

test("fresh release runner rejects an unexpected executable in the unsigned app bundle", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => {
          await writeArtifact(appBundle, dmg);
          const unexpected = join(appBundle, "Contents/MacOS/unexpected-helper");
          await writeFile(unexpected, "unexpected executable");
          await chmod(unexpected, 0o755);
        },
      }),
      releaseError("RELEASE_PACKAGE_CONTENT_UNEXPECTED"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("fresh release runner rejects a dynamic library payload in the unsigned app bundle", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-runner-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeReleaseInputs(root);

  try {
    await assert.rejects(
      () => runFreshUnsignedMacosRelease({
        root,
        execute: async () => {
          await writeArtifact(appBundle, dmg);
          await mkdir(join(appBundle, "Contents/Frameworks"), { recursive: true });
          await writeFile(join(appBundle, "Contents/Frameworks/unexpected.dylib"), "unexpected library");
        },
      }),
      releaseError("RELEASE_PACKAGE_CONTENT_UNEXPECTED"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("release input fingerprint excludes generated output and changes only with allowed source inputs", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-inputs-"));
  try {
    await writeReleaseInputs(root);
    const initial = await collectReleaseInputFingerprint(root);
    await writeFixtureFile(join(root, "target/aarch64-apple-darwin/release/generated"), "ignored");
    await writeFixtureFile(join(root, "apps/desktop/dist/app.bundle.js"), "ignored");
    await writeFixtureFile(join(root, "apps/desktop/node_modules/example/index.js"), "ignored");
    const generatedChanged = await collectReleaseInputFingerprint(root);
    await writeFile(join(root, "apps/desktop/src/desktop_entry.ts"), "changed source");
    const sourceChanged = await collectReleaseInputFingerprint(root);

    assert.deepEqual(initial, generatedChanged);
    assert.notEqual(initial.digest, sourceChanged.digest);
    assert.equal(initial.fileCount, 10);
    assert.equal(JSON.stringify(initial).includes(root), false);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("DMG identity verification accepts only a read-only mounted app matching the fresh app bundle", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-dmg-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeArtifact(appBundle, dmg);
  const commands: Array<{ executable: string; args: readonly string[] }> = [];

  try {
    await verifyUnsignedMacosDmgAppIdentity({
      root,
      execute: async (command) => {
        commands.push(command);
        if (command.args[0] === "attach") {
          assert.equal(command.executable, "/usr/bin/hdiutil");
          assert.deepEqual(command.args.slice(0, 4), ["attach", "-readonly", "-nobrowse", "-mountpoint"]);
          await cp(appBundle, join(command.args[4], "Sponzey Cabinet.app"), { recursive: true });
        }
      },
    });

    assert.deepEqual(commands.map((command) => command.args[0]), ["attach", "detach"]);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("DMG identity verification rejects a mounted app whose logical bundle differs", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-dmg-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeArtifact(appBundle, dmg);

  try {
    await assert.rejects(
      () => verifyUnsignedMacosDmgAppIdentity({
        root,
        execute: async (command) => {
          if (command.args[0] === "attach") {
            const mountedApp = join(command.args[4], "Sponzey Cabinet.app");
            await cp(appBundle, mountedApp, { recursive: true });
            await writeFile(join(mountedApp, "Contents/MacOS/cabinet-desktop-shell"), "different executable");
          }
        },
      }),
      releaseError("RELEASE_DMG_APP_MISMATCH"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("DMG identity verification rejects missing mounted app and mount failure with stable codes", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-dmg-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg");
  await writeArtifact(appBundle, dmg);

  try {
    await assert.rejects(
      () => verifyUnsignedMacosDmgAppIdentity({ root, execute: async () => {} }),
      releaseError("RELEASE_DMG_APP_MISSING"),
    );
    await assert.rejects(
      () => verifyUnsignedMacosDmgAppIdentity({
        root,
        execute: async () => { throw new Error("hdiutil unavailable"); },
      }),
      releaseError("RELEASE_DMG_MOUNT_FAILED"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("DMG identity verification reports detach failure after an otherwise matching mount", async () => {
  const root = await mkdtemp(join(tmpdir(), "cabinet-release-dmg-"));
  const appBundle = join(root, "target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app");
  const dmg = join(root, "target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch.dmg");
  await writeArtifact(appBundle, dmg);

  try {
    await assert.rejects(
      () => verifyUnsignedMacosDmgAppIdentity({
        root,
        execute: async (command) => {
          if (command.args[0] === "attach") {
            await cp(appBundle, join(command.args[4], "Sponzey Cabinet.app"), { recursive: true });
            return;
          }
          throw new Error("detach failed");
        },
      }),
      releaseError("RELEASE_DMG_DETACH_FAILED"),
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

async function writeArtifact(
  appBundle: string,
  dmg: string,
  plist = bundleInfo(),
  { includeNotices = true, includeIcon = true }: { includeNotices?: boolean; includeIcon?: boolean } = {},
): Promise<void> {
  const executable = join(appBundle, "Contents/MacOS/cabinet-desktop-shell");
  await mkdir(join(appBundle, "Contents/MacOS"), { recursive: true });
  await mkdir(join(dmg, ".."), { recursive: true });
  await writeFile(executable, fixtureArm64MachO());
  await chmod(executable, 0o755);
  await writeFile(join(appBundle, "Contents/Info.plist"), plist);
  await mkdir(join(appBundle, "Contents/Resources"), { recursive: true });
  if (includeNotices) {
    const root = resolve(appBundle, "../../../../../..");
    let notices;
    try {
      notices = await readFile(join(root, "apps/desktop/resources/THIRD_PARTY_NOTICES.txt"));
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      notices = Buffer.from("Sponzey Cabinet Third-Party Notices\nfixture notices\n");
    }
    await writeFile(join(appBundle, "Contents/Resources/THIRD_PARTY_NOTICES.txt"), notices);
  }
  if (includeIcon) {
    const root = resolve(appBundle, "../../../../../..");
    let icon;
    try {
      icon = await readFile(join(root, "apps/desktop/src-tauri/icons/sponzey-cabinet-icon-v1.icns"));
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      icon = fixtureIcon();
    }
    await writeFile(join(appBundle, "Contents/Resources/sponzey-cabinet-icon-v1.icns"), icon);
  }
  await writeFile(dmg, "fresh dmg");
}

function bundleInfo({ version = "1.0.0", iconFile = "sponzey-cabinet-icon-v1.icns" }: { version?: string; iconFile?: string } = {}): string {
  return `<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.sponzey.cabinet</string>
<key>CFBundleExecutable</key><string>cabinet-desktop-shell</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>${version}</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>26.0</string>
<key>CFBundleIconFile</key><string>${iconFile}</string>
</dict></plist>`;
}

async function writeReleaseInputs(root: string): Promise<void> {
  const files = [
    ["Cargo.toml", "[workspace]"],
    ["Cargo.lock", "version = 3"],
    ["package.json", "{}"],
    ["package-lock.json", "{}"],
    ["apps/desktop/src/desktop_entry.ts", "export {};"],
    ["apps/desktop/src-tauri/icons/sponzey-cabinet-icon-v1.icns", fixtureIcon()],
    ["apps/desktop/resources/THIRD_PARTY_NOTICES.txt", "Sponzey Cabinet Third-Party Notices\nfixture notices\n"],
    ["crates/cabinet-domain/src/lib.rs", "pub struct Domain;"],
    ["packages/client-core/index.ts", "export {};"],
    ["scripts/build_desktop_assets.mjs", "export {};"],
  ] as const;
  await Promise.all(files.map(([path, content]) => writeFixtureFile(join(root, path), content)));
}

async function writeFixtureFile(path: string, content: string | Buffer): Promise<void> {
  await mkdir(join(path, ".."), { recursive: true });
  await writeFile(path, content);
}

function fixtureArm64MachO(): Buffer {
  const bytes = Buffer.alloc(128);
  bytes.writeUInt32LE(0xfeedfacf, 0);
  bytes.writeUInt32LE(0x0100000c, 4);
  bytes.writeUInt32LE(2, 12);
  bytes.writeUInt32LE(2, 16);
  bytes.writeUInt32LE(96, 20);
  bytes.writeUInt32LE(0x19, 32);
  bytes.writeUInt32LE(72, 36);
  bytes.writeUInt32LE(0x80000028, 104);
  bytes.writeUInt32LE(24, 108);
  return bytes;
}

function fixtureIcon(): Buffer {
  const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/jN8AAAAASUVORK5CYII=", "base64");
  const bytes = Buffer.alloc(16 + png.length);
  bytes.write("icns", 0, "ascii");
  bytes.writeUInt32BE(bytes.length, 4);
  bytes.write("ic07", 8, "ascii");
  bytes.writeUInt32BE(8 + png.length, 12);
  png.copy(bytes, 16);
  return bytes;
}

function releaseError(code: string): (error: unknown) => boolean {
  return (error) => error instanceof ReleaseBuildError && error.code === code;
}
