/** Offline evidence boundary for reviewed, version-pinned upstream license files.
 * This is not a license-ID fallback or a legal-compatibility checker. A record
 * binds one package resolution to immutable upstream files and local byte hashes.
 * Missing evidence stays missing; collection never downloads or infers a text.
 */
import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, resolve } from "node:path";

const EVIDENCE_PATH = "scripts/license-sources";

export class PinnedLicenseSourceError extends Error {
  constructor(code) {
    super(code);
    this.code = code;
  }
}

/** Reads reviewed build inputs once; an absent manifest provides no exceptions. */
export async function loadPinnedLicenseSources(root) {
  let manifest;
  try {
    manifest = JSON.parse(await readFile(join(root, EVIDENCE_PATH, "manifest.json"), "utf8"));
  } catch (error) {
    if (error.code === "ENOENT") return [];
    fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
  }
  if (manifest?.schemaVersion !== 1 || !Array.isArray(manifest.packages)) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
  const identities = new Set();
  for (const entry of manifest.packages) {
    if (!entry || !["npm", "cargo"].includes(entry.ecosystem)
      || ![entry.name, entry.version, entry.license].every(safeText)
      || !/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+$/.test(entry.repository)
      || !/^[a-f0-9]{40}$/.test(entry.revision)
      || !Array.isArray(entry.files) || entry.files.length === 0) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
    const identity = `${entry.ecosystem}:${entry.name}@${entry.version}`;
    if (identities.has(identity)) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
    identities.add(identity);
    const standardFiles = new Set();
    let declarationCount = 0;
    for (const file of entry.files) {
      const base = `https://raw.githubusercontent.com/${entry.repository.slice("https://github.com/".length)}/${entry.revision}/`;
      if (!file || !safeRelative(file.path) || !/^[a-f0-9]{64}$/.test(file.sha256) || typeof file.url !== "string") {
        fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
      }
      if (file.kind === "upstream-license" || file.kind === "upstream-declaration") {
        if (!file.url.startsWith(base) || !safeRelative(file.url.slice(base.length))) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
        if (file.kind === "upstream-declaration") declarationCount++;
      } else if (file.kind === "referenced-standard") {
        const standard = /^https:\/\/raw\.githubusercontent\.com\/spdx\/license-list-data\/[a-f0-9]{40}\/text\/(MIT|Apache-2\.0|Zlib|MPL-2\.0)\.txt$/.exec(file.url)?.[1];
        if (!standard || standardFiles.has(standard)) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
        standardFiles.add(standard);
      } else fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
    }
    if (standardFiles.size) {
      const expected = entry.license.split(/\s+OR\s+|\s+AND\s+|\//);
      if (declarationCount !== 1 || expected.length !== standardFiles.size
        || expected.some(id => !standardFiles.has(id))) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
    } else if (declarationCount) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
  }
  return manifest.packages;
}

/** Returns only exact-resolution evidence. Cargo VCS or npm lock integrity and
 * repository must match; every local payload is bounded and SHA-256 verified.
 * An unmatched version returns no text, so the notice builder fails closed.
 */
export async function readPinnedPackageLicenseTexts(root, packageRoot, identity, pins) {
  const pin = pins.find(p => p.ecosystem === identity.ecosystem && p.name === identity.name && p.version === identity.version);
  if (!pin) return [];
  if (pin.license !== identity.license || pin.repository !== canonicalRepository(identity.repository)) {
    fail("THIRD_PARTY_NOTICE_SOURCE_IDENTITY_MISMATCH");
  }
  if (identity.ecosystem === "npm") {
    if (!safeText(pin.integrity) || pin.integrity !== identity.integrity) fail("THIRD_PARTY_NOTICE_SOURCE_IDENTITY_MISMATCH");
  } else {
    let vcs;
    try {
      vcs = JSON.parse(await readFile(join(packageRoot, ".cargo_vcs_info.json"), "utf8"));
    } catch {
      fail("THIRD_PARTY_NOTICE_SOURCE_IDENTITY_MISMATCH");
    }
    if (vcs?.git?.sha1 !== pin.revision) fail("THIRD_PARTY_NOTICE_SOURCE_IDENTITY_MISMATCH");
  }
  const texts = [];
  const evidenceRoot = await realpath(join(root, EVIDENCE_PATH));
  for (const file of pin.files) {
    let bytes;
    try {
      const path = await realpath(resolve(evidenceRoot, file.path));
      if (!safeRelative(relative(evidenceRoot, path))) fail("THIRD_PARTY_NOTICE_SOURCE_INVALID");
      bytes = await readFile(path);
    } catch (error) {
      if (error instanceof PinnedLicenseSourceError) throw error;
      fail("THIRD_PARTY_NOTICE_SOURCE_TEXT_MISSING");
    }
    if (createHash("sha256").update(bytes).digest("hex") !== file.sha256) fail("THIRD_PARTY_NOTICE_SOURCE_DIGEST_MISMATCH");
    if (!safeText(bytes.toString("utf8"))) fail("THIRD_PARTY_NOTICE_SOURCE_TEXT_MISSING");
    texts.push(`Source: ${file.url}\nSHA-256: ${file.sha256}\n\n${bytes.toString("utf8")}`);
  }
  return texts;
}

function canonicalRepository(value) {
  const url = typeof value === "string" ? value : value?.url;
  if (typeof url !== "string") return undefined;
  const candidate = url.replace(/^git\+/, "").replace(/#.*$/, "").replace(/\/$/, "");
  const match = /^https:\/\/github\.com\/([\w.-]+)\/([\w.-]+?)(?:\.git)?(?:\/tree\/[^/]+\/[^?#]+)?$/.exec(candidate);
  return match ? `https://github.com/${match[1]}/${match[2]}` : undefined;
}

function safeRelative(value) {
  return safeText(value) && !isAbsolute(value) && !value.includes("\\")
    && !value.includes("%") && !value.includes("?") && !value.includes("#")
    && value.split("/").every(part => part !== "" && part !== "." && part !== "..");
}

function safeText(value) {
  return typeof value === "string" && value.trim() !== "" && !value.includes("\0");
}

function fail(code) {
  throw new PinnedLicenseSourceError(code);
}
