import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { readFile, writeFile, readdir, lstat, realpath } from "node:fs/promises";
import { join, relative } from "node:path";

const stage = process.argv[2];
assert.ok(stage === "initial" || stage === "restart");
const ownership = JSON.parse(await readFile(".tasks/task076-owned-profile.json", "utf8"));
assert.match(ownership.profile, /^\/tmp\/cabinet-assets-app-smoke\.[A-Za-z0-9]+$/);
const root = ownership.profile;
const rootStat = await lstat(root);
assert.ok(rootStat.isDirectory() && !rootStat.isSymbolicLink());
assert.equal(rootStat.dev, ownership.dev);
assert.equal(rootStat.ino, ownership.ino);
assert.equal(await realpath(root), ownership.canonical);
const hash = value => createHash("sha256").update(value).digest("hex");
const workspace = "workspace-1";
const workspaceHex = Buffer.from(workspace).toString("hex");
const unused = "2142f54f2bd88700b1fdf7eb233fb97568eaba7a4e1d5faa03a8993eaa320b5a";
const preserved = "817ca69e01a58ff75b4d1aa46b80353c39783c574939a0f18e2697f7e423c812";
async function plainRead(path) {
  const stat = await lstat(path);
  assert.ok(stat.isFile() && !stat.isSymbolicLink() && stat.size <= 2097152);
  return readFile(path);
}
async function absent(path) {
  await assert.rejects(lstat(path), error => error.code === "ENOENT");
}
async function files(path) {
  const result = [];
  for (const name of (await readdir(path)).sort()) {
    const child = join(path, name);
    const stat = await lstat(child);
    assert.ok(!stat.isSymbolicLink());
    if (stat.isDirectory()) result.push(...await files(child));
    else { assert.ok(stat.isFile()); result.push(child); }
  }
  return result;
}
function checkedText(bytes) {
  const lines = bytes.toString("utf8").trimEnd().split("\n");
  assert.match(lines[0], /^schema\t[124]$/);
  const payload = lines.slice(2).join("\n") + "\n";
  let checksum = 0xcbf29ce484222325n;
  for (const byte of Buffer.from(payload)) checksum = BigInt.asUintN(64, (checksum ^ BigInt(byte)) * 0x100000001b3n);
  assert.equal(lines[1], "checksum\t" + checksum.toString(16).padStart(16, "0"));
  return lines.slice(2).map(line => line.split("\t"));
}
const snapshot = {};
const journals = await files(join(root, "operations/asset-original-deletion/records", hash(workspace)));
assert.equal(journals.length, 1);
const journalBytes = await plainRead(journals[0]);
const envelope = JSON.parse(journalBytes);
assert.equal(envelope.schema, 1);
assert.equal(envelope.checksum, hash(envelope.payload));
const record = JSON.parse(envelope.payload);
assert.equal(record.asset, unused);
assert.equal(record.workspace, workspace);
assert.equal(record.version, 1);
assert.equal(record.state, "completed");
assert.equal(record.checkpoint, null);
assert.equal(journals[0], join(root, "operations/asset-original-deletion/records", hash(workspace), hash(record.operation) + ".delete"));
snapshot.journal = hash(journalBytes);
for (const asset of [unused, preserved]) {
  const object = join(root, "assets/objects", workspaceHex, asset.slice(0, 2), asset + ".bin");
  const metadata = join(root, "assets/metadata", workspaceHex, asset + ".asset");
  if (asset === unused) { await absent(object); await absent(metadata); }
  else {
    const bytes = await plainRead(object);
    assert.equal(hash(bytes), preserved);
    const metadataBytes = await plainRead(metadata);
    const values = Object.fromEntries(checkedText(metadataBytes));
    assert.equal(values.id, preserved);
    assert.equal(values.version, "1");
    assert.equal(Number(values.size), bytes.length);
    snapshot.object = hash(bytes);
    snapshot.metadata = hash(metadataBytes);
  }
}
const associations = join(root, "assets/associations", workspaceHex, "by-asset");
try { assert.equal((await files(join(associations, unused))).length, 0); }
catch (error) { if (error.code !== "ENOENT") throw error; }
const links = await files(join(associations, preserved));
assert.equal(links.length, 1);
const linkFields = Object.fromEntries(checkedText(await plainRead(links[0])));
assert.equal(linkFields.asset, preserved);
const documentHex = linkFields.document;
assert.equal(links[0], join(associations, preserved, documentHex + ".link"));
const marker = JSON.parse(await plainRead(join(root, "current-document-attachment-projections", workspaceHex, documentHex, "current.json")));
assert.equal(marker.schema_version, 1);
assert.equal(marker.state, "ready");
assert.deepEqual(marker.references, [{ asset_id: preserved, label: Buffer.from(linkFields.label, "hex").toString("utf8") }]);
const projection = (await plainRead(join(root, "current-document-revision-projections", workspaceHex, documentHex, "current.projection"))).toString("utf8");
assert.ok(projection.split("\n").includes("revision=" + marker.revision_number));
let archivedAttachmentReferences = 0;
for (const pointer of (await files(join(root, "canvases", workspaceHex))).filter(path => path.endsWith("/current.canvas"))) {
  const fields = Object.fromEntries(checkedText(await plainRead(pointer)));
  const revision = join(pointer.slice(0, -"current.canvas".length), "revisions", fields.revision.padStart(20, "0") + ".canvas");
  const rows = checkedText(await plainRead(revision));
  assert.ok(rows.some(row => row[0] === "lifecycle" && row[1] === "archived"));
  assert.ok(!rows.some(row => row[0] === "node" && row[2] === "attachment" && row[3] === unused));
  archivedAttachmentReferences += rows.filter(row => row[0] === "node" && row[2] === "attachment" && row[3] === preserved).length;
  snapshot[relative(root, pointer)] = hash(await plainRead(pointer));
  snapshot[relative(root, revision)] = hash(await plainRead(revision));
}
assert.equal(archivedAttachmentReferences, 1);
const sql = `SELECT json_object('unused_keys',(SELECT count(*) FROM asset_projection_keys WHERE workspace='${workspace}' AND asset='${unused}'),'unused_fts',(SELECT count(*) FROM asset_search_fts WHERE workspace='${workspace}' AND asset='${unused}'),'preserved_keys',(SELECT count(*) FROM asset_projection_keys WHERE workspace='${workspace}' AND asset='${preserved}'),'preserved_fts',(SELECT count(*) FROM asset_search_fts WHERE workspace='${workspace}' AND asset='${preserved}'),'fault_triggers',(SELECT count(*) FROM sqlite_master WHERE type='trigger' AND name='cabinet_unused_delete_smoke_failure'));`;
const db = join(root, "search-projection.sqlite");
const integrity = await promisify(execFile)("/usr/bin/sqlite3", ["-readonly", db, "PRAGMA quick_check;"]);
assert.equal(integrity.stdout.trim(), "ok");
const counts = JSON.parse((await promisify(execFile)("/usr/bin/sqlite3", ["-readonly", db, sql])).stdout);
assert.deepEqual(counts, { unused_keys: 0, unused_fts: 0, preserved_keys: 1, preserved_fts: 1, fault_triggers: 0 });
snapshot.counts = counts;
for (const name of ["authoring-current", "document-current-pointers", "current-document-revision-projections", "current-document-attachment-projections", "assets/associations"]) {
  for (const path of await files(join(root, name))) snapshot[relative(root, path)] = hash(await plainRead(path));
}
if (stage === "restart") assert.deepEqual(snapshot, JSON.parse(await readFile(".tasks/task076-initial-storage-snapshot.json", "utf8")));
await writeFile(`.tasks/task076-${stage}-storage-snapshot.json`, JSON.stringify(snapshot) + "\n", { flag: "wx", mode: 0o600 });
console.log(`storage_${stage}=passed operation_count=1 completed=true unused_original_absent=true unused_metadata_absent=true unused_fts=0 unused_keys=0 fault_triggers=0 preserved_document_references=1 preserved_archived_canvas_references=1 restart_match=${stage === "restart"}`);
