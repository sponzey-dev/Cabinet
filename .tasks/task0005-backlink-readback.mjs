import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstat, readFile, readdir, realpath, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

const stage = process.argv[2];
assert.ok(['empty', 'linked', 'linked-observed', 'renamed', 'renamed-observed', 'restart'].includes(stage));
const owner = JSON.parse(await readFile('.tasks/task0002-owned-profile.json', 'utf8'));
const root = owner.canonical;
const stat = await lstat(root);
assert.ok(stat.isDirectory() && !stat.isSymbolicLink());
assert.equal(stat.dev, owner.dev); assert.equal(stat.ino, owner.ino); assert.equal(stat.uid, owner.uid);
assert.equal(stat.mode & 0o777, 0o700); assert.equal(await realpath(root), root);
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const byId = join(root, 'authoring-current/workspace-1/documents/by-id');
const renamed = stage.startsWith('renamed') || stage === 'restart';
const expected = new Map([
  ['인수 기준선', '# 인수 기준선\n\n같은 Mac의 격리 저장 검증입니다.\n\n#검증/기준선\n'],
  ...(stage === 'empty' ? [] : [[renamed ? '연결 출처 변경' : '연결 출처', `# ${renamed ? '연결 출처 변경' : '연결 출처'}\n\n[[인수 기준선]] [[인수 기준선]]\n`]]),
]);
const fields = bytes => Object.fromEntries(bytes.toString('utf8').trimEnd().split('\n').map(line => { const at = line.indexOf('='); assert.ok(at > 0); return [line.slice(0, at), line.slice(at + 1)]; }));
const documents = [];
for (const id of await readdir(byId)) {
  const metadata = fields(await readFile(join(byId, id, 'metadata.txt')));
  const body = await readFile(join(byId, id, 'body.md'));
  assert.ok(expected.has(metadata.title)); assert.equal(body.toString('utf8'), expected.get(metadata.title));
  const history = (await readFile(join(root, 'document-versions/workspace-1/documents', id, 'history.txt'), 'utf8')).trimEnd().split('\n');
  assert.equal(history.length, metadata.title === '인수 기준선' || !renamed ? 2 : 3);
  const pointer = fields(await readFile(join(root, 'document-current-pointers', Buffer.from('workspace-1').toString('hex'), Buffer.from(id).toString('hex'), 'current.pointer')));
  assert.equal(Buffer.from(pointer.version, 'hex').toString('utf8'), history.at(-1));
  documents.push({ id, title: metadata.title, digest: hash(body), history: history.length });
}
assert.equal(documents.length, expected.size);
const db = new DatabaseSync(join(root, 'search-projection.sqlite'), { readOnly: true });
try {
  assert.equal(db.prepare('PRAGMA quick_check').get().quick_check, 'ok');
  const rows = db.prepare('SELECT document,title,body FROM search_fts WHERE workspace=?').all('workspace-1');
  assert.equal(rows.length, expected.size);
  for (const row of rows) { assert.equal(row.body, expected.get(row.title)); assert.ok(documents.some(d => d.id === row.document && d.title === row.title)); }
} finally { db.close(); }
let projectedBacklinks = 0;
if (stage !== 'empty') {
  const source = documents.find(d => d.title !== '인수 기준선');
  const target = documents.find(d => d.title === '인수 기준선');
  const projection = await readFile(join(root, 'link-projections', Buffer.from('workspace-1').toString('hex'), Buffer.from(source.id).toString('hex') + '.snapshot'), 'utf8');
  projectedBacklinks = projection.split('\n').filter(line => line.startsWith('backlink\t' + Buffer.from(target.id).toString('hex') + '\t')).length;
  assert.equal(projectedBacklinks, 2);
}
const authority = createHash('sha256');
async function digestTree(path) {
  for (const name of (await readdir(path)).sort()) {
    const child = join(path, name); const s = await lstat(child);
    assert.ok(!s.isSymbolicLink()); authority.update(name);
    if (s.isDirectory()) await digestTree(child);
    else { assert.ok(s.isFile()); authority.update(await readFile(child)); }
  }
}
for (const namespace of ['authoring-current', 'document-current-pointers', 'document-versions', 'document-operation-journal-store']) { authority.update(namespace); await digestTree(join(root, namespace)); }
const receipt = JSON.parse(await readFile('.tasks/task0005-local-release-receipt.json', 'utf8'));
const result = {
  sourceFingerprint: receipt.sourceFingerprint, appDigest: receipt.appDigest,
  documentCount: documents.length, histories: documents.map(d => d.history).sort(),
  bodyDigests: documents.map(d => d.digest).sort(), canonicalAndFtsMatch: true,
  projectedBacklinks, authorityDigest: authority.digest('hex'),
};
if (stage.endsWith('-observed')) assert.deepEqual(result, JSON.parse(await readFile(`.tasks/task0005-${stage.replace('-observed', '')}-readback.json`, 'utf8')));
if (stage === 'restart') assert.deepEqual(result, JSON.parse(await readFile('.tasks/task0005-renamed-readback.json', 'utf8')));
await writeFile(`.tasks/task0005-${stage}-readback.json`, JSON.stringify(result, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
console.log(`backlinks_readback=${stage} passed=true documents=${result.documentCount} canonical_fts_match=true projected_links=${projectedBacklinks} query_no_write=${stage.endsWith('-observed')}`);
