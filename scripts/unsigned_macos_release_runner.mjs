import { createHash } from "node:crypto";
import { lstat, mkdir, mkdtemp, readFile, readdir, readlink, rename, rm, rmdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { isAbsolute, join, relative, resolve } from "node:path";

const TARGET = "aarch64-apple-darwin";
const RELEASE_LABEL = "1.0.0-rc.1";
const BUNDLE_VERSION = "1.0.0";
const MINIMUM_SYSTEM_VERSION = "26.0";
const APP_NAME = "Sponzey Cabinet.app";
const EXECUTABLE_RELATIVE_PATH = "Contents/MacOS/cabinet-desktop-shell";
const THIRD_PARTY_NOTICES_RELATIVE_PATH = "Contents/Resources/THIRD_PARTY_NOTICES.txt";
const ICON_FILE_NAME = "cabinet_app_icon.icns";
const ICON_RELATIVE_PATH = `Contents/Resources/${ICON_FILE_NAME}`;
const APPROVED_ICON_RELATIVE_PATH = `apps/desktop/src-tauri/icons/${ICON_FILE_NAME}`;
const BUNDLE_IDENTIFIER = "com.sponzey.cabinet";
const FORBIDDEN_LIBRARY_DIRECTORY_PATHS = new Set(["Contents/Frameworks", "Contents/Libraries"]);
const FORBIDDEN_LIBRARY_SUFFIXES = [".dylib", ".so"];
const SOURCE_ROOTS = Object.freeze(["apps/desktop", "crates", "packages", "scripts"]);
const SOURCE_FILES = Object.freeze(["Cargo.toml", "Cargo.lock", "package.json", "package-lock.json", "resources/cabinet_app_icon.svg"]);
const GENERATED_DIRECTORY_NAMES = new Set([".git", "dist", "node_modules", "target"]);
// A clean Tauri build creates these inside the source tree. The build script,
// capability definitions and packaged ICNS remain part of the fingerprint.
const TAURI_GENERATED_OUTPUTS = new Set([
  "apps/desktop/src-tauri/gen/schemas",
  "apps/desktop/src-tauri/icons/icon.png",
]);

export class ReleaseBuildError extends Error {
  constructor(code) {
    super(code);
    this.code = code;
  }
}

export function parseMacosReleaseTag(tag) {
  const match = typeof tag === "string" && /^v((?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*))$/u.exec(tag);
  if (!match || match[0] !== tag) fail("RELEASE_TAG_INVALID");
  return match[1];
}

export function createUnsignedMacosTauriBuildCommand(root, releaseTag) {
  const projectRoot = normalizeRoot(root);
  const config = releaseTag === undefined
    ? "src-tauri/tauri.conf.json"
    : JSON.stringify({ version: parseMacosReleaseTag(releaseTag) });
  return Object.freeze({
    executable: join(projectRoot, "node_modules/.bin/tauri"),
    args: Object.freeze([
      "build",
      "--config", config,
      "--target", TARGET,
      "--bundles", "app,dmg",
      "--no-sign",
      "--ci",
      "--",
      "--locked",
      "--offline",
      "-j1",
    ]),
    cwd: join(projectRoot, "apps/desktop"),
  });
}

export async function collectReleaseInputFingerprint(root) {
  const projectRoot = normalizeRoot(root);
  const entries = [];
  for (const sourceRoot of SOURCE_ROOTS) {
    await collectReleaseSourceFiles(projectRoot, sourceRoot, entries);
  }
  for (const sourceFile of SOURCE_FILES) {
    const bytes = await readRequiredSourceFile(join(projectRoot, sourceFile));
    entries.push({ path: sourceFile, bytes });
  }
  if (entries.length === 0) fail("RELEASE_SOURCE_SET_EMPTY");

  const ordered = entries.sort((left, right) => left.path.localeCompare(right.path));
  return Object.freeze({
    digest: digestText(ordered.map(({ path, bytes }) => frame(path, bytes.length, digestBytes(bytes))).join("")),
    fileCount: ordered.length,
  });
}

/**
 * Stages prior macOS/DMG outputs recoverably, invokes the supplied build boundary,
 * and returns a path-free receipt after fresh artifacts pass structural checks.
 * When executeDmg is supplied, DMG identity and receipt readback are part of
 * the same replacement transaction, before previous artifacts are discarded.
 */
export async function runFreshUnsignedMacosRelease({ root, execute, executeDmg, releaseTag }) {
  const projectRoot = normalizeRoot(root);
  const bundleVersion = releaseTag === undefined ? BUNDLE_VERSION : parseMacosReleaseTag(releaseTag);
  if (typeof execute !== "function") fail("RELEASE_EXECUTOR_INVALID");
  if (executeDmg !== undefined && typeof executeDmg !== "function") fail("RELEASE_DMG_EXECUTOR_INVALID");
  const expectedNotices = await readGeneratedNotices(projectRoot);
  const source = await collectReleaseInputFingerprint(projectRoot);

  const bundleRoot = join(projectRoot, "target", TARGET, "release/bundle");
  const macosOutput = join(bundleRoot, "macos");
  const dmgOutput = join(bundleRoot, "dmg");
  await prepareBundleNamespace(projectRoot);
  const stage = join(bundleRoot, ".unsigned-release-previous");
  try {
    await mkdir(stage, { mode: 0o700 });
  } catch {
    fail("RELEASE_BUNDLE_RECOVERY_REQUIRED");
  }
  const stageIdentity = await lstat(stage);
  const moved = new Set();
  let phase = "staging";
  try {
    for (const name of ["macos", "dmg"]) {
      const path = join(bundleRoot, name);
      const stat = await optionalDirectory(path);
      if (stat) {
        await rename(path, join(stage, name));
        moved.add(name);
      }
    }
    phase = "building";
    const receipt = await buildAndVerifyUnsignedArtifacts({
      projectRoot, execute, expectedNotices, source, macosOutput, dmgOutput, releaseTag, bundleVersion,
    });
    if (executeDmg) {
      await verifyUnsignedMacosDmgAppIdentity({ root: projectRoot, execute: executeDmg });
      await verifyUnsignedMacosArtifactReceipt({
        root: projectRoot, appBundle: join(macosOutput, APP_NAME),
        dmg: await findSingleDmg(dmgOutput), receipt: { ...receipt, dmgAppVerified: true },
      });
    }
    phase = "verified";
    await checkBundleStage(projectRoot, stage, stageIdentity);
    await rm(stage, { recursive: true });
    return receipt;
  } catch (error) {
    try {
      await checkBundleStage(projectRoot, stage, stageIdentity);
      // Once verification succeeds, a cleanup error must not roll back from
      // a possibly partially removed previous bundle. Keep the verified output.
      if (phase === "verified") fail("RELEASE_BUNDLE_RECOVERY_REQUIRED");
      for (const name of ["macos", "dmg"]) {
        if (phase === "staging" && !moved.has(name)) continue;
        const output = join(bundleRoot, name);
        if (await optionalDirectory(output)) await rm(output, { recursive: true });
        if (moved.has(name)) await rename(join(stage, name), output);
      }
      await rmdir(stage);
    } catch {
      fail("RELEASE_BUNDLE_RECOVERY_REQUIRED");
    }
    if (error instanceof ReleaseBuildError) throw error;
    fail("RELEASE_BUNDLE_REPLACEMENT_FAILED");
  }
}

async function prepareBundleNamespace(projectRoot) {
  let path = projectRoot;
  await optionalDirectory(path);
  for (const name of ["target", TARGET, "release", "bundle"]) {
    path = join(path, name);
    if (!(await optionalDirectory(path))) {
      await mkdir(path);
      await optionalDirectory(path);
    }
  }
}

async function optionalDirectory(path) {
  try {
    const stat = await lstat(path);
    if (!stat.isDirectory() || stat.isSymbolicLink()) fail("RELEASE_BUNDLE_NAMESPACE_INVALID");
    return stat;
  } catch (error) {
    if (error.code === "ENOENT") return undefined;
    if (error instanceof ReleaseBuildError) throw error;
    fail("RELEASE_BUNDLE_NAMESPACE_INVALID");
  }
}

async function checkBundleStage(projectRoot, stage, identity) {
  let path = projectRoot;
  for (const name of ["target", TARGET, "release", "bundle"]) {
    path = join(path, name);
    if (!(await optionalDirectory(path))) fail("RELEASE_BUNDLE_RECOVERY_REQUIRED");
  }
  const current = await optionalDirectory(stage);
  if (!current || current.dev !== identity.dev || current.ino !== identity.ino) {
    fail("RELEASE_BUNDLE_RECOVERY_REQUIRED");
  }
}

async function buildAndVerifyUnsignedArtifacts({
  projectRoot, execute, expectedNotices, source, macosOutput, dmgOutput, releaseTag, bundleVersion,
}) {

  try {
    await execute(createUnsignedMacosTauriBuildCommand(projectRoot, releaseTag));
  } catch (error) {
    if (error instanceof ReleaseBuildError) throw error;
    fail("RELEASE_TAURI_BUILD_FAILED");
  }
  const builtSource = await collectReleaseInputFingerprint(projectRoot)
    .catch(() => fail("RELEASE_SOURCE_CHANGED_DURING_BUILD"));
  if (builtSource.digest !== source.digest || builtSource.fileCount !== source.fileCount) {
    fail("RELEASE_SOURCE_CHANGED_DURING_BUILD");
  }

  const appBundle = join(macosOutput, APP_NAME);
  const executable = join(appBundle, EXECUTABLE_RELATIVE_PATH);
  await assertDirectory(appBundle, "RELEASE_APP_BUNDLE_MISSING");
  await assertExecutable(executable);
  await assertArm64MachOExecutable(executable);
  await assertUnsignedBundleMetadata(appBundle, bundleVersion);
  await assertAppIcon(appBundle, projectRoot);
  await assertThirdPartyNotices(appBundle, expectedNotices);
  await assertAllowedPackageContent(appBundle);
  const dmg = await findSingleDmg(dmgOutput);

  return Object.freeze({
    releaseLabel: releaseTag ?? RELEASE_LABEL,
    bundleVersion,
    minimumSystemVersion: MINIMUM_SYSTEM_VERSION,
    target: TARGET,
    signed: false,
    sourceFingerprint: source.digest,
    sourceFileCount: source.fileCount,
    appDigest: await digestBundle(appBundle),
    dmgDigest: await digestFile(dmg),
  });
}

/** Validates a prior read-only artifact receipt against the exact current
 * source, app and DMG. It does not rebuild or launch the app. */
export async function verifyUnsignedMacosArtifactReceipt({ root, appBundle, dmg, receipt }) {
  const projectRoot = normalizeRoot(root);
  let bundleVersion;
  try {
    bundleVersion = receipt?.releaseLabel === RELEASE_LABEL ? BUNDLE_VERSION : parseMacosReleaseTag(receipt?.releaseLabel);
  } catch {
    fail("RELEASE_RECEIPT_INVALID");
  }
  if (typeof appBundle !== "string" || !isAbsolute(appBundle)
    || typeof dmg !== "string" || !isAbsolute(dmg)
    || !receipt || receipt.bundleVersion !== bundleVersion
    || receipt.minimumSystemVersion !== MINIMUM_SYSTEM_VERSION || receipt.target !== TARGET
    || receipt.signed !== false || receipt.dmgAppVerified !== true
    || !Number.isSafeInteger(receipt.sourceFileCount) || receipt.sourceFileCount < 1
    || ![receipt.sourceFingerprint, receipt.appDigest, receipt.dmgDigest].every(value =>
      typeof value === "string" && /^[a-f0-9]{64}$/.test(value))) {
    fail("RELEASE_RECEIPT_INVALID");
  }
  const source = await collectReleaseInputFingerprint(projectRoot);
  if (source.digest !== receipt.sourceFingerprint || source.fileCount !== receipt.sourceFileCount) {
    fail("RELEASE_RECEIPT_MISMATCH");
  }
  await assertDirectory(appBundle, "RELEASE_APP_BUNDLE_MISSING");
  const executable = join(appBundle, EXECUTABLE_RELATIVE_PATH);
  await assertExecutable(executable);
  await assertArm64MachOExecutable(executable);
  await assertUnsignedBundleMetadata(appBundle, bundleVersion);
  await assertAppIcon(appBundle, projectRoot);
  await assertThirdPartyNotices(appBundle, await readGeneratedNotices(projectRoot));
  await assertAllowedPackageContent(appBundle);
  if ((await digestBundle(appBundle)) !== receipt.appDigest || (await digestFile(dmg)) !== receipt.dmgDigest) {
    fail("RELEASE_RECEIPT_MISMATCH");
  }
}

/**
 * Confirms that the single fresh DMG contains the exact logical app bundle
 * built beside it. This tooling-only check mounts read-only and never installs.
 */
export async function verifyUnsignedMacosDmgAppIdentity({ root, execute }) {
  const projectRoot = normalizeRoot(root);
  if (typeof execute !== "function") fail("RELEASE_DMG_EXECUTOR_INVALID");
  const bundleRoot = join(projectRoot, "target", TARGET, "release/bundle");
  const appBundle = join(bundleRoot, "macos", APP_NAME);
  const dmg = await findSingleDmg(join(bundleRoot, "dmg"));
  await assertDirectory(appBundle, "RELEASE_APP_BUNDLE_MISSING");
  const mountpoint = await createDmgMountpoint();
  let attached = false;
  let primaryError;
  let cleanupError;

  try {
    await execute(createDmgAttachCommand(dmg, mountpoint));
    attached = true;
    const mountedApp = join(mountpoint, APP_NAME);
    await assertDirectory(mountedApp, "RELEASE_DMG_APP_MISSING");
    if ((await digestBundle(appBundle)) !== (await digestBundle(mountedApp))) {
      fail("RELEASE_DMG_APP_MISMATCH");
    }
  } catch (error) {
    primaryError = error instanceof ReleaseBuildError
      ? error
      : new ReleaseBuildError("RELEASE_DMG_MOUNT_FAILED");
  }

  if (attached) {
    try {
      await execute(createDmgDetachCommand(mountpoint));
    } catch {
      cleanupError = new ReleaseBuildError("RELEASE_DMG_DETACH_FAILED");
    }
  }
  // Failed detach leaves the volume mounted. Never traverse its contents.
  // A failed/partial attach is ambiguous too: only remove an empty directory.
  if (!cleanupError) {
    try {
      await rmdir(mountpoint);
    } catch {
      cleanupError = new ReleaseBuildError("RELEASE_DMG_MOUNTPOINT_CLEANUP_FAILED");
    }
  }

  if (primaryError) throw primaryError;
  if (cleanupError) throw cleanupError;
}

function createDmgAttachCommand(dmg, mountpoint) {
  return Object.freeze({
    executable: "/usr/bin/hdiutil",
    args: Object.freeze(["attach", "-readonly", "-nobrowse", "-mountpoint", mountpoint, dmg]),
  });
}

function createDmgDetachCommand(mountpoint) {
  return Object.freeze({
    executable: "/usr/bin/hdiutil",
    args: Object.freeze(["detach", mountpoint]),
  });
}

async function createDmgMountpoint() {
  try {
    return await mkdtemp(join(tmpdir(), "sponzey-cabinet-dmg-"));
  } catch {
    fail("RELEASE_DMG_MOUNTPOINT_CREATE_FAILED");
  }
}

async function assertUnsignedBundleMetadata(appBundle, bundleVersion) {
  if (await pathExists(join(appBundle, "Contents/_CodeSignature"))) {
    fail("RELEASE_BUNDLE_SIGNED");
  }
  const plistPath = join(appBundle, "Contents/Info.plist");
  let plist;
  try {
    plist = await readFile(plistPath, "utf8");
  } catch {
    fail("RELEASE_INFO_PLIST_MISSING");
  }
  const fields = [
    ["CFBundleIdentifier", BUNDLE_IDENTIFIER, "RELEASE_BUNDLE_IDENTIFIER_INVALID"],
    ["CFBundleExecutable", "cabinet-desktop-shell", "RELEASE_BUNDLE_EXECUTABLE_INVALID"],
    ["CFBundlePackageType", "APPL", "RELEASE_BUNDLE_TYPE_INVALID"],
    ["CFBundleShortVersionString", bundleVersion, "RELEASE_BUNDLE_VERSION_INVALID"],
    ["CFBundleVersion", "1", "RELEASE_BUNDLE_BUILD_INVALID"],
    ["LSMinimumSystemVersion", MINIMUM_SYSTEM_VERSION, "RELEASE_BUNDLE_MINIMUM_OS_INVALID"],
    ["CFBundleIconFile", ICON_FILE_NAME, "RELEASE_BUNDLE_ICON_METADATA_INVALID"],
  ];
  for (const [key, expected, errorCode] of fields) {
    if (readPlistString(plist, key) !== expected) fail(errorCode);
  }
}

async function assertAppIcon(appBundle, projectRoot) {
  let icon;
  try {
    icon = await lstat(join(appBundle, ICON_RELATIVE_PATH));
  } catch {
    fail("RELEASE_PACKAGE_ICON_MISSING");
  }
  if (!icon.isFile() || icon.size === 0) fail("RELEASE_PACKAGE_ICON_INVALID");
  const bundled = await readFile(join(appBundle, ICON_RELATIVE_PATH));
  if (!isValidIcns(bundled)) fail("RELEASE_PACKAGE_ICON_INVALID");
  let approved;
  try {
    approved = await readFile(join(projectRoot, APPROVED_ICON_RELATIVE_PATH));
  } catch {
    fail("RELEASE_APPROVED_ICON_INVALID");
  }
  if (!isValidIcns(approved)) fail("RELEASE_APPROVED_ICON_INVALID");
  if (!bundled.equals(approved)) fail("RELEASE_PACKAGE_ICON_MISMATCH");
}

async function assertArm64MachOExecutable(path) {
  let binary;
  try {
    binary = await readFile(path);
  } catch {
    fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
  }
  if (binary.length < 32 || binary.readUInt32LE(0) !== 0xfeedfacf) fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
  if (binary.readUInt32LE(4) !== 0x0100000c) fail("RELEASE_EXECUTABLE_ARCH_INVALID");
  if (binary.readUInt32LE(12) !== 2) fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
  const commandCount = binary.readUInt32LE(16);
  const commandBytes = binary.readUInt32LE(20);
  if (commandCount < 2 || commandBytes < 16 || commandBytes > binary.length - 32) fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
  let offset = 32;
  let hasSegment = false;
  let hasMain = false;
  for (let index = 0; index < commandCount; index++) {
    if (offset + 8 > 32 + commandBytes) fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
    const type = binary.readUInt32LE(offset);
    const size = binary.readUInt32LE(offset + 4);
    if (size < 8 || offset + size > 32 + commandBytes) fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
    hasSegment ||= type === 0x19;
    hasMain ||= type === 0x80000028;
    offset += size;
  }
  if (offset !== 32 + commandBytes || !hasSegment || !hasMain) fail("RELEASE_EXECUTABLE_FORMAT_INVALID");
}

function isValidIcns(bytes) {
  if (bytes.length < 16 || bytes.toString("ascii", 0, 4) !== "icns" || bytes.readUInt32BE(4) !== bytes.length) {
    return false;
  }
  const pngSignature = Buffer.from("89504e470d0a1a0a", "hex");
  let offset = 8;
  let imageChunk = false;
  while (offset < bytes.length) {
    if (offset + 8 > bytes.length) return false;
    const kind = bytes.toString("ascii", offset, offset + 4);
    const length = bytes.readUInt32BE(offset + 4);
    if (length < 8 || offset + length > bytes.length) return false;
    if (/^ic(?:0[7-9]|1[0-4])$/.test(kind)) {
      const payload = offset + 8;
      if (length < 41 || !bytes.subarray(payload, payload + 8).equals(pngSignature)
        || bytes.readUInt32BE(payload + 8) !== 13 || bytes.toString("ascii", payload + 12, payload + 16) !== "IHDR"
        || bytes.readUInt32BE(payload + 16) === 0 || bytes.readUInt32BE(payload + 20) === 0) return false;
      imageChunk = true;
    }
    offset += length;
  }
  return imageChunk && offset === bytes.length;
}

async function assertAllowedPackageContent(appBundle) {
  await inspectPackageContent(appBundle, appBundle);
}

async function readGeneratedNotices(projectRoot) {
  const path = join(projectRoot, "apps/desktop/resources/THIRD_PARTY_NOTICES.txt");
  let notices;
  try {
    if (!(await lstat(path)).isFile()) fail("RELEASE_NOTICE_SOURCE_INVALID");
    notices = await readFile(path);
  } catch (error) {
    if (error instanceof ReleaseBuildError) throw error;
    fail("RELEASE_NOTICE_SOURCE_MISSING");
  }
  if (!validNotices(notices)) fail("RELEASE_NOTICE_SOURCE_INVALID");
  return notices;
}

async function assertThirdPartyNotices(appBundle, expectedNotices) {
  let notices;
  try {
    notices = await readFile(join(appBundle, THIRD_PARTY_NOTICES_RELATIVE_PATH));
  } catch {
    fail("RELEASE_PACKAGE_NOTICES_MISSING");
  }
  if (!validNotices(notices)) fail("RELEASE_PACKAGE_NOTICES_INVALID");
  if (!notices.equals(expectedNotices)) fail("RELEASE_PACKAGE_NOTICES_MISMATCH");
}

function validNotices(bytes) {
  const header = Buffer.from("Sponzey Cabinet Third-Party Notices\n");
  return bytes.length > header.length && bytes.subarray(0, header.length).equals(header);
}

async function inspectPackageContent(appBundle, currentPath) {
  let entries;
  try {
    entries = await readdir(currentPath, { withFileTypes: true });
  } catch {
    fail("RELEASE_PACKAGE_CONTENT_INVALID");
  }
  for (const entry of entries) {
    const path = join(currentPath, entry.name);
    const relativePath = relative(appBundle, path).replaceAll("\\", "/");
    if (entry.isDirectory()) {
      if (FORBIDDEN_LIBRARY_DIRECTORY_PATHS.has(relativePath)) {
        fail("RELEASE_PACKAGE_CONTENT_UNEXPECTED");
      }
      await inspectPackageContent(appBundle, path);
      continue;
    }
    if (!entry.isFile()) fail("RELEASE_PACKAGE_CONTENT_UNEXPECTED");
    if (FORBIDDEN_LIBRARY_SUFFIXES.some((suffix) => relativePath.endsWith(suffix))) {
      fail("RELEASE_PACKAGE_CONTENT_UNEXPECTED");
    }
    let stat;
    try {
      stat = await lstat(path);
    } catch {
      fail("RELEASE_PACKAGE_CONTENT_INVALID");
    }
    if ((stat.mode & 0o111) !== 0 && relativePath !== EXECUTABLE_RELATIVE_PATH) {
      fail("RELEASE_PACKAGE_CONTENT_UNEXPECTED");
    }
  }
}

function readPlistString(plist, key) {
  const keyMarkup = `<key>${key}</key>`;
  const position = plist.indexOf(keyMarkup);
  if (position < 0) return undefined;
  const remainder = plist.slice(position + keyMarkup.length);
  const match = remainder.match(/^\s*<string>([^<]*)<\/string>/);
  return match?.[1];
}

async function pathExists(path) {
  try {
    await lstat(path);
    return true;
  } catch {
    return false;
  }
}

async function collectReleaseSourceFiles(projectRoot, sourceRoot, entries) {
  const directory = join(projectRoot, sourceRoot);
  let children;
  try {
    children = await readdir(directory, { withFileTypes: true });
  } catch {
    fail("RELEASE_SOURCE_ROOT_MISSING");
  }
  for (const child of children.sort((left, right) => left.name.localeCompare(right.name))) {
    const path = join(sourceRoot, child.name).replaceAll("\\", "/");
    if (TAURI_GENERATED_OUTPUTS.has(path)) continue;
    if (child.isDirectory()) {
      if (!GENERATED_DIRECTORY_NAMES.has(child.name)) {
        await collectReleaseSourceFiles(projectRoot, join(sourceRoot, child.name), entries);
      }
    } else if (child.isFile()) {
      entries.push({ path, bytes: await readRequiredSourceFile(join(projectRoot, path)) });
    } else if (!child.isSymbolicLink()) {
      fail("RELEASE_SOURCE_ENTRY_INVALID");
    }
  }
}

async function readRequiredSourceFile(path) {
  try {
    return await readFile(path);
  } catch {
    fail("RELEASE_SOURCE_INPUT_MISSING");
  }
}

function normalizeRoot(root) {
  if (typeof root !== "string" || !isAbsolute(root)) fail("RELEASE_ROOT_INVALID");
  return resolve(root);
}

async function assertDirectory(path, code) {
  try {
    if (!(await lstat(path)).isDirectory()) fail(code);
  } catch (error) {
    if (error instanceof ReleaseBuildError) throw error;
    fail(code);
  }
}

async function assertExecutable(path) {
  try {
    const stat = await lstat(path);
    if (!stat.isFile() || (stat.mode & 0o111) === 0) fail("RELEASE_EXECUTABLE_MISSING");
  } catch (error) {
    if (error instanceof ReleaseBuildError) throw error;
    fail("RELEASE_EXECUTABLE_MISSING");
  }
}

async function findSingleDmg(directory) {
  let entries;
  try {
    entries = await readdir(directory, { withFileTypes: true });
  } catch {
    fail("RELEASE_DMG_MISSING");
  }
  const dmgs = entries
    .filter((entry) => entry.isFile() && entry.name.endsWith(".dmg"))
    .map((entry) => join(directory, entry.name));
  if (dmgs.length === 0) fail("RELEASE_DMG_MISSING");
  if (dmgs.length !== 1) fail("RELEASE_DMG_AMBIGUOUS");
  return dmgs[0];
}

async function digestBundle(bundleRoot) {
  const entries = await describeBundleFiles(bundleRoot, bundleRoot);
  if (entries.length === 0) fail("RELEASE_APP_BUNDLE_EMPTY");
  return digestText(entries.join(""));
}

async function describeBundleFiles(bundleRoot, currentPath) {
  const entries = await readdir(currentPath, { withFileTypes: true });
  const descriptions = [];
  for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
    const path = join(currentPath, entry.name);
    const relativePath = relative(bundleRoot, path).replaceAll("\\", "/");
    if (entry.isDirectory()) {
      descriptions.push(...await describeBundleFiles(bundleRoot, path));
    } else if (entry.isFile()) {
      const bytes = await readFile(path);
      descriptions.push(frame(relativePath, bytes.length, digestBytes(bytes)));
    } else if (entry.isSymbolicLink()) {
      const target = await readlink(path);
      descriptions.push(frame(relativePath, target.length, digestText(target)));
    } else {
      fail("RELEASE_APP_BUNDLE_ENTRY_INVALID");
    }
  }
  return descriptions;
}

async function digestFile(path) {
  try {
    const stat = await lstat(path);
    if (!stat.isFile() || stat.size === 0) fail("RELEASE_DMG_INVALID");
    return digestBytes(await readFile(path));
  } catch (error) {
    if (error instanceof ReleaseBuildError) throw error;
    fail("RELEASE_DMG_INVALID");
  }
}

function frame(path, byteLength, digest) {
  return `${path.length}:${path}${String(byteLength).length}:${byteLength}${digest.length}:${digest}`;
}

function digestBytes(value) {
  return createHash("sha256").update(value).digest("hex");
}

function digestText(value) {
  return digestBytes(Buffer.from(value, "utf8"));
}

function fail(code) {
  throw new ReleaseBuildError(code);
}
