import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstat, readFile, readdir, realpath, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

const stage = process.argv[2];
assert.ok(['initial', 'restart'].includes(stage));
const owner = JSON.parse(await readFile('.tasks/task0002-owned-profile.json', 'utf8'));
const root = owner.canonical;
const rootStat = await lstat(root);
assert.ok(rootStat.isDirectory() && !rootStat.isSymbolicLink());
assert.equal(rootStat.dev, owner.dev);
assert.equal(rootStat.ino, owner.ino);
assert.equal(await realpath(root), root);
const expected = '# 인수 기준선\n\n같은 Mac의 격리 저장 검증입니다.\n\n#검증/기준선\n';
const expectedTitle = '인수 기준선';
const hash = value => createHash('sha256').update(value).digest('hex');
async function plainRead(path, limit = 1024 * 1024) {
  const stat = await lstat(path);
  assert.ok(stat.isFile() && !stat.isSymbolicLink() && stat.size <= limit);
  return readFile(path);
}
function fields(bytes) {
  return Object.fromEntries(bytes.toString('utf8').trimEnd().split('\n').map(line => {
    const at = line.indexOf('=');
    assert.ok(at > 0);
    return [line.slice(0, at), line.slice(at + 1)];
  }));
}
const workspace = 'workspace-1';
const workspaceHex = Buffer.from(workspace).toString('hex');
const byId = join(root, 'authoring-current', workspace, 'documents/by-id');
const documents = await readdir(byId);
assert.equal(documents.length, 1);
const document = documents[0];
const documentHex = Buffer.from(document).toString('hex');
const body = await plainRead(join(byId, document, 'body.md'));
assert.equal(body.toString('utf8'), expected);
const metadataBytes = await plainRead(join(byId, document, 'metadata.txt'));
const metadata = fields(metadataBytes);
assert.equal(metadata.id, document);
assert.equal(metadata.title, expectedTitle);
const pointerBytes = await plainRead(join(root, 'document-current-pointers', workspaceHex, documentHex, 'current.pointer'), 4096);
const pointer = fields(pointerBytes);
assert.equal(pointer.schema, '1');
const version = Buffer.from(pointer.version, 'hex').toString('utf8');
const versionHome = join(root, 'document-versions', workspace, 'documents', document);
const historyBytes = await plainRead(join(versionHome, 'history.txt'));
const history = historyBytes.toString('utf8').trimEnd().split('\n');
assert.equal(history.length, 2);
assert.equal(new Set(history).size, 2);
assert.equal(history.at(-1), version);
const segment = value => [...Buffer.from(value)].map(byte => /[A-Za-z0-9_-]/.test(String.fromCharCode(byte)) ? String.fromCharCode(byte) : '~' + byte.toString(16).padStart(2, '0')).join('');
const committed = join(versionHome, 'snapshots', segment(version));
const versionEntry = fields(await plainRead(join(committed, 'entry.txt')));
assert.equal(versionEntry.version_id, version);
assert.equal(versionEntry.document_id, document);
assert.equal(versionEntry.revision_number, '2');
const snapshot = await plainRead(join(committed, 'body.md'));
assert.ok(snapshot.equals(body));
const revisionBytes = await plainRead(join(root, 'current-document-revision-projections', workspaceHex, documentHex, 'current.projection'), 4096);
const revision = fields(revisionBytes);
assert.equal(revision.schema, '1');
assert.equal(Buffer.from(revision.version, 'hex').toString('utf8'), version);
assert.equal(revision.revision, '2');
const association = JSON.parse(await plainRead(join(root, 'current-document-attachment-projections', workspaceHex, documentHex, 'current.json')));
assert.equal(association.schema_version, 1);
assert.equal(association.state, 'ready');
assert.equal(association.revision_number, 2);
assert.deepEqual(association.references, []);
const journalHome = join(root, 'document-operation-journal-store/document-operation-journal');
const journals = [];
for (const name of (await readdir(journalHome)).filter(name => name.endsWith('.json'))) journals.push(JSON.parse(await plainRead(join(journalHome, name))));
assert.equal(journals.length, 2);
assert.ok(journals.every(record => record.state === 'committed' && record.document_id === document && history.includes(record.result_version_id)));
const db = new DatabaseSync(join(root, 'search-projection.sqlite'), { readOnly: true });
let searchRows, mapEntries, keyEntries;
try {
  assert.equal(db.prepare('PRAGMA quick_check').get().quick_check, 'ok');
  searchRows = db.prepare('SELECT title, body FROM search_fts WHERE workspace=? AND document=?').all(workspace, document);
  assert.equal(searchRows.length, 1);
  assert.equal(searchRows[0].title, expectedTitle);
  assert.equal(searchRows[0].body, expected);
  assert.equal(db.prepare('SELECT count(*) AS n FROM search_fts WHERE search_fts MATCH ? AND workspace=?').get('인수', workspace).n, 1);
  mapEntries = db.prepare('SELECT count(*) AS n FROM knowledge_resource_map WHERE workspace=? AND source_id=?').get(workspace, document).n;
  keyEntries = db.prepare('SELECT count(*) AS n FROM document_projection_keys WHERE workspace=? AND document=?').get(workspace, document).n;
  assert.equal(mapEntries, 1);
  assert.equal(keyEntries, 1);
} finally { db.close(); }
const receipt = JSON.parse(await readFile('.tasks/task0002-local-release-receipt.json', 'utf8'));
const result = {
  sourceFingerprint: receipt.sourceFingerprint, appDigest: receipt.appDigest,
  documentKeyHash: hash(document), versionKeyHash: hash(version),
  currentBodyDigest: hash(body), committedSnapshotDigest: hash(snapshot), metadataDigest: hash(metadataBytes),
  pointerDigest: hash(pointerBytes), revisionDigest: hash(revisionBytes), historyDigest: hash(historyBytes),
  documentCount: 1, historyCount: 2, currentRevision: 2, titleMatches: true,
  currentAndCommittedBodyMatch: true, readyAssociations: 0, committedOperations: 2,
  ftsRows: searchRows.length, resourceMapEntries: mapEntries, projectionKeyEntries: keyEntries, sqliteIntegrity: 'ok',
};
if (stage === 'restart') assert.deepEqual(result, JSON.parse(await readFile('.tasks/task0002-initial-readback.json', 'utf8')));
await writeFile(`.tasks/task0002-${stage}-readback.json`, JSON.stringify(result, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
console.log(`canary_${stage}=passed current=1 history=2 revision=2 committed_operations=2 fts=1 map=1 exact_restart_match=${stage === 'restart'}`);
