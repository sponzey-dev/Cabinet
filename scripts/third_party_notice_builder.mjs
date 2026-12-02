import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, realpath, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { promisify } from "node:util";
import { loadPinnedLicenseSources, PinnedLicenseSourceError, readPinnedPackageLicenseTexts } from "./third_party_license_sources.mjs";

const executeFile = promisify(execFile);
const NOTICE_RELATIVE_PATH = "apps/desktop/resources/THIRD_PARTY_NOTICES.txt";
const LICENSE_FILE_PATTERN = /^(?:licen[cs]e|copying|notice)(?:[-_.].*)?$/i;
const NODE_PACKAGE_PATH = /^(?:node_modules\/(?:@[a-z0-9_.-]+\/)?[a-z0-9_.-]+\/)*node_modules\/(?:@[a-z0-9_.-]+\/)?[a-z0-9_.-]+$/i;
const CARGO_METADATA_ARGUMENTS = Object.freeze([
  "metadata",
  "--locked",
  "--offline",
  "--format-version",
  "1",
  "--filter-platform",
  "aarch64-apple-darwin",
]);

export class ThirdPartyNoticeError extends Error {
  constructor(code) {
    super(code);
    this.code = code;
  }
}

/**
 * Collects each locked package's own license files, with relative origin and
 * byte digest. Missing text or mismatched installed npm identity fails before
 * writing the bundle resource; a shared license identifier is not provenance.
 * Cargo metadata is the locked/offline manifest authority. No network lookup or
 * legal-compatibility determination is performed here.
 */
export async function buildThirdPartyNotices(root, { cargoMetadata = readCargoMetadata } = {}) {
  const projectRoot = normalizeRoot(root);
  let nodePackages, rustPackages;
  try {
    const pins = await loadPinnedLicenseSources(projectRoot);
    [nodePackages, rustPackages] = await Promise.all([
      collectNodePackages(projectRoot, pins),
      collectRustPackages(projectRoot, cargoMetadata, pins),
    ]);
  } catch (error) {
    if (error instanceof PinnedLicenseSourceError) fail(error.code);
    throw error;
  }
  const contents = renderThirdPartyNotices({ nodePackages, rustPackages });
  const outputPath = join(projectRoot, NOTICE_RELATIVE_PATH);
  await mkdir(dirname(outputPath), { recursive: true });
  await writeFile(outputPath, contents, "utf8");
  return Object.freeze({ outputPath, nodePackageCount: nodePackages.length, rustPackageCount: rustPackages.length });
}

export function renderThirdPartyNotices({ nodePackages, rustPackages }) {
  const normalizedNode = normalizePackages(nodePackages, "npm");
  const normalizedRust = normalizePackages(rustPackages, "cargo");
  return [
    "Sponzey Cabinet Third-Party Notices",
    "This artifact contains full license texts for the dependency resolutions bundled for this release.",
    "",
    ...normalizedNode.map(renderPackage),
    ...normalizedRust.map(renderPackage),
  ].join("\n\n").trimEnd() + "\n";
}

async function collectNodePackages(projectRoot, pins) {
  let lock;
  try {
    lock = JSON.parse(await readFile(join(projectRoot, "package-lock.json"), "utf8"));
  } catch {
    fail("THIRD_PARTY_NOTICE_NODE_LOCK_INVALID");
  }
  if (!lock || typeof lock !== "object" || !lock.packages || typeof lock.packages !== "object") {
    fail("THIRD_PARTY_NOTICE_NODE_LOCK_INVALID");
  }

  const packages = [];
  for (const [packagePath, metadata] of Object.entries(lock.packages)) {
    if (!packagePath.startsWith("node_modules/") || !metadata || typeof metadata !== "object" || metadata.link === true) continue;
    if (!NODE_PACKAGE_PATH.test(packagePath) || packagePath.split("/").some((part) => part === "." || part === "..")) {
      fail("THIRD_PARTY_NOTICE_NODE_PATH_INVALID");
    }
    const name = packagePath.split("node_modules/").at(-1);
    if (name.startsWith("@sponzey-cabinet/")) continue;
    const packageRoot = join(projectRoot, packagePath);
    if (!await directoryExists(packageRoot)) {
      if (metadata.optional === true) continue;
      fail("THIRD_PARTY_NOTICE_NODE_PACKAGE_MISSING");
    }
    if (!isSafeDescendant(await realpath(projectRoot), await realpath(packageRoot))) {
      fail("THIRD_PARTY_NOTICE_NODE_PATH_INVALID");
    }
    const version = requiredText(metadata.version, "THIRD_PARTY_NOTICE_NODE_VERSION_MISSING");
    const license = requiredText(metadata.license, "THIRD_PARTY_NOTICE_NODE_LICENSE_MISSING");
    const installed = await assertNodeIdentity(packageRoot, { name, version, license });
    const ownTexts = await collectLicenseTexts(packageRoot);
    packages.push({
      name,
      version,
      license,
      texts: ownTexts.length ? ownTexts : await readPinnedPackageLicenseTexts(projectRoot, packageRoot, {
        ecosystem: "npm", name, version, license, repository: installed.repository, integrity: metadata.integrity,
      }, pins),
    });
  }
  return packages;
}

async function collectRustPackages(projectRoot, cargoMetadata, pins) {
  let metadata;
  try {
    metadata = await cargoMetadata(projectRoot);
  } catch (error) {
    if (error instanceof ThirdPartyNoticeError) throw error;
    fail("THIRD_PARTY_NOTICE_CARGO_METADATA_FAILED");
  }
  if (!metadata || typeof metadata !== "object" || !Array.isArray(metadata.packages)) {
    fail("THIRD_PARTY_NOTICE_CARGO_METADATA_INVALID");
  }

  const packages = [];
  for (const packageMetadata of metadata.packages) {
    if (!packageMetadata || typeof packageMetadata !== "object" || packageMetadata.source == null) continue;
    const manifestPath = requiredText(packageMetadata.manifest_path, "THIRD_PARTY_NOTICE_CARGO_MANIFEST_MISSING");
    const identity = {
      ecosystem: "cargo",
      name: requiredText(packageMetadata.name, "THIRD_PARTY_NOTICE_CARGO_NAME_MISSING"),
      version: requiredText(packageMetadata.version, "THIRD_PARTY_NOTICE_CARGO_VERSION_MISSING"),
      license: requiredText(packageMetadata.license, "THIRD_PARTY_NOTICE_CARGO_LICENSE_MISSING"),
      repository: packageMetadata.repository,
    };
    const ownTexts = await collectLicenseTexts(dirname(manifestPath), packageMetadata.license_file);
    packages.push({
      ...identity,
      texts: ownTexts.length ? ownTexts : await readPinnedPackageLicenseTexts(projectRoot, dirname(manifestPath), identity, pins),
    });
  }
  return packages;
}

async function assertNodeIdentity(packageRoot, identity) {
  let installed;
  try {
    installed = JSON.parse(await readFile(join(packageRoot, "package.json"), "utf8"));
  } catch {
    fail("THIRD_PARTY_NOTICE_NODE_IDENTITY_MISMATCH");
  }
  if (!installed || Object.entries(identity).some(([key, value]) => installed[key] !== value)) {
    fail("THIRD_PARTY_NOTICE_NODE_IDENTITY_MISMATCH");
  }
  return installed;
}

async function readCargoMetadata(projectRoot) {
  const { stdout } = await executeFile("cargo", CARGO_METADATA_ARGUMENTS, {
    cwd: projectRoot,
    maxBuffer: 32 * 1024 * 1024,
  });
  try {
    return JSON.parse(stdout);
  } catch {
    fail("THIRD_PARTY_NOTICE_CARGO_METADATA_INVALID");
  }
}

async function collectLicenseTexts(packageRoot, licenseFile) {
  const resolvedRoot = normalizeRoot(packageRoot);
  const names = new Set();
  if (typeof licenseFile === "string" && licenseFile.trim() !== "") {
    const candidate = resolve(resolvedRoot, licenseFile);
    if (!isSafeDescendant(resolvedRoot, candidate)) fail("THIRD_PARTY_NOTICE_LICENSE_PATH_INVALID");
    names.add(relative(resolvedRoot, candidate));
  }
  let entries;
  try {
    entries = await readdir(resolvedRoot, { withFileTypes: true });
  } catch {
    fail("THIRD_PARTY_NOTICE_LICENSE_DIRECTORY_MISSING");
  }
  for (const entry of entries) {
    if ((entry.isFile() || entry.isSymbolicLink()) && LICENSE_FILE_PATTERN.test(entry.name)) names.add(entry.name);
  }
  if (names.size === 0) return [];

  const texts = [];
  const actualRoot = await realpath(resolvedRoot);
  for (const name of [...names].sort((left, right) => left.localeCompare(right))) {
    const path = resolve(resolvedRoot, name);
    if (!isSafeDescendant(resolvedRoot, path)) fail("THIRD_PARTY_NOTICE_LICENSE_PATH_INVALID");
    try {
      if (!isSafeDescendant(actualRoot, await realpath(path))) fail("THIRD_PARTY_NOTICE_LICENSE_PATH_INVALID");
      const text = await readFile(path, "utf8");
      requiredText(text, "THIRD_PARTY_NOTICE_TEXT_MISSING");
      const digest = createHash("sha256").update(text).digest("hex");
      texts.push(`Source: package/${name}\nSHA-256: ${digest}\n\n${text}`);
    } catch (error) {
      if (error instanceof ThirdPartyNoticeError) throw error;
      fail("THIRD_PARTY_NOTICE_TEXT_MISSING");
    }
  }
  return texts;
}

function normalizePackages(packages, ecosystem) {
  if (!Array.isArray(packages)) fail("THIRD_PARTY_NOTICE_PACKAGES_INVALID");
  const identities = new Set();
  const normalized = packages.map((packageEntry) => {
    if (!packageEntry || typeof packageEntry !== "object") fail("THIRD_PARTY_NOTICE_PACKAGE_INVALID");
    const name = requiredText(packageEntry.name, "THIRD_PARTY_NOTICE_NAME_MISSING");
    const version = requiredText(packageEntry.version, "THIRD_PARTY_NOTICE_VERSION_MISSING");
    const license = requiredText(packageEntry.license, "THIRD_PARTY_NOTICE_LICENSE_MISSING");
    if (!Array.isArray(packageEntry.texts) || packageEntry.texts.length === 0) fail("THIRD_PARTY_NOTICE_TEXT_MISSING");
    const texts = packageEntry.texts.map((text) => requiredText(text, "THIRD_PARTY_NOTICE_TEXT_MISSING"));
    const identity = `${ecosystem}\u0000${name}\u0000${version}`;
    if (identities.has(identity)) fail("THIRD_PARTY_NOTICE_DUPLICATE");
    identities.add(identity);
    return Object.freeze({ ecosystem, name, version, license, texts: Object.freeze([...new Set(texts)].sort()) });
  });
  return normalized.sort((left, right) => left.name.localeCompare(right.name) || left.version.localeCompare(right.version));
}

function renderPackage({ ecosystem, name, version, license, texts }) {
  return [
    `===== ${ecosystem} | ${name} | ${version} | ${license} =====`,
    ...texts,
  ].join("\n\n");
}

function requiredText(value, errorCode) {
  if (typeof value !== "string" || value.trim() === "" || value.includes("\u0000")) fail(errorCode);
  return value.trim();
}

function normalizeRoot(value) {
  if (typeof value !== "string" || value.trim() === "") fail("THIRD_PARTY_NOTICE_ROOT_INVALID");
  return resolve(value);
}

function isSafeDescendant(root, candidate) {
  const path = relative(root, candidate);
  return path !== "" && !path.startsWith("..") && !isAbsolute(path);
}

async function directoryExists(path) {
  try {
    return (await lstat(path)).isDirectory();
  } catch {
    return false;
  }
}

function fail(code) {
  throw new ThirdPartyNoticeError(code);
}
