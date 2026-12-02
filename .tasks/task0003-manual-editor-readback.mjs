import assert from 'node:assert/strict';
import { constants } from 'node:fs';
import { open, lstat, readFile, readdir, realpath, writeFile } from 'node:fs/promises';
import { basename, dirname, join } from 'node:path';
import { tmpdir } from 'node:os';
import { DatabaseSync } from 'node:sqlite';
async function main() {
  const owner = JSON.parse(await readFile('.tasks/task0002-owned-profile.json', 'utf8'));
  const root = owner.canonical; const stat = await lstat(root);
  assert.equal(dirname(root), await realpath(tmpdir())); assert.ok(basename(root).startsWith('cabinet-local-acceptance-'));
  assert.ok(stat.isDirectory() && !stat.isSymbolicLink()); assert.equal(await realpath(root), root);
  assert.equal(stat.dev, owner.dev); assert.equal(stat.ino, owner.ino); assert.equal(stat.uid, owner.uid); assert.equal(stat.mode & 0o777, 0o700);
  const marker = await open(join(root, '.cabinet-local-acceptance'), constants.O_RDONLY | constants.O_NOFOLLOW);
  try {
    const info = await marker.stat(); assert.ok(info.isFile()); assert.equal(info.uid, owner.uid); assert.equal(info.nlink, 1);
    assert.equal(info.mode & 0o777, 0o600); assert.equal(info.size, 28); assert.equal(await marker.readFile('utf8'), 'cabinet-local-acceptance-v1\n');
  } finally { await marker.close(); }
  const receipt = JSON.parse(await readFile('.tasks/task0003-newline-release-receipt.json', 'utf8'));
  assert.equal(owner.process.appDigest, receipt.appDigest);
  assert.equal(owner.process.sourceFingerprint, receipt.sourceFingerprint);
  process.kill(owner.process.pid, 0);
  const fields = text => Object.fromEntries(text.trimEnd().split('\n').map(line => { const at = line.indexOf('='); assert.ok(at > 0); return [line.slice(0, at), line.slice(at + 1)]; }));
  const hex = value => Buffer.from(value).toString('hex');
  const encode = value => [...Buffer.from(value)].map(byte => /[a-zA-Z0-9_-]/.test(String.fromCharCode(byte)) ? String.fromCharCode(byte) : `~${byte.toString(16).padStart(2, '0')}`).join('');
  const current = join(root, 'authoring-current/workspace-1/documents/by-id');
  const identities = await readdir(current); assert.ok(identities.length >= 8 && identities.length <= 100);
  const db = new DatabaseSync(join(root, 'search-projection.sqlite'), { readOnly: true });
  let verified = 0; let missingSearch = 0; let minimumHistory = Infinity; let currentGraphs = 0; let cleanGraphs = 0; const requestedNewlineFixtures = [];
  try {
    for (const identity of identities) {
      const metadata = fields(await readFile(join(current, identity, 'metadata.txt'), 'utf8'));
      assert.equal(metadata.id, identity);
      const body = await readFile(join(current, identity, 'body.md'));
      if (body.toString('utf8').startsWith('조합 확인\n')) requestedNewlineFixtures.push({
        physicalLines: body.toString('utf8').split('\n').length,
        lineFeeds: [...body].filter(byte => byte === 10).length,
        exactRequestedTwoLines: body.equals(Buffer.from('조합 확인\n한글 입력 보존')),
        bytes: body.length,
      });
      const pointer = fields(await readFile(join(root, 'document-current-pointers', hex('workspace-1'), hex(identity), 'current.pointer'), 'utf8'));
      const version = Buffer.from(pointer.version, 'hex').toString('utf8');
      const versionsRoot = join(root, 'document-versions/workspace-1/documents', identity);
      const history = (await readFile(join(versionsRoot, 'history.txt'), 'utf8')).trimEnd().split('\n');
      if (body.toString('utf8').startsWith('조합 확인\n')) requestedNewlineFixtures.at(-1).historyEntries = history.length;
      if (body.toString('utf8').startsWith('조합 확인\n')) {
        const report = requestedNewlineFixtures.at(-1);
        report.manualEditMarkerPresent = body.toString('utf8').includes('편집 저장 확인');
        report.originalTwoLinePrefixPreserved = body.toString('utf8').startsWith('조합 확인\n한글 입력 보존');
        report.initialSnapshotPreserved = (await readFile(join(versionsRoot, 'snapshots', encode(history[0]), 'body.md'))).equals(Buffer.from('조합 확인\n한글 입력 보존'));
      }
      assert.equal(history.at(-1), version); assert.equal(new Set(history).size, history.length);
      minimumHistory = Math.min(minimumHistory, history.length);
      assert.ok((await readFile(join(versionsRoot, 'snapshots', encode(version), 'body.md'))).equals(body));
      const rows = db.prepare('SELECT title,body FROM search_fts WHERE workspace=? AND document=?').all('workspace-1', identity);
      if (rows.length !== 1 || rows[0].title !== metadata.title || rows[0].body !== body.toString('utf8')) missingSearch++;
      let graphText;
      try { graphText = await readFile(join(root, 'graph-projections', hex('workspace-1'), hex(identity) + '.snapshot'), 'utf8'); }
      catch (error) { if (error.code !== 'ENOENT') throw error; }
      if (graphText) {
        const lines = graphText.trimEnd().split('\n');
        assert.equal(lines[0], 'schema\t1');
        const payload = lines.slice(2).join('\n') + '\n';
        let checksum = 0xcbf29ce484222325n;
        for (const byte of Buffer.from(payload)) checksum = BigInt.asUintN(64, (checksum ^ BigInt(byte)) * 0x100000001b3n);
        assert.equal(lines[1], 'checksum\t' + checksum.toString(16).padStart(16, '0'));
        const values = Object.fromEntries(lines.slice(2).filter(line => /^(revision|center|status)\t/.test(line)).map(line => line.split('\t')));
        assert.equal(Buffer.from(values.center, 'hex').toString('utf8'), identity);
        if (Buffer.from(values.revision, 'hex').toString('utf8') === version) currentGraphs++;
        if (values.status === 'clean') cleanGraphs++;
      }
      verified++;
    }
  } finally { db.close(); }
  const result = { requestedNewlineFixtures, sourceFingerprint: receipt.sourceFingerprint, appDigest: owner.process.appDigest, currentGraphProjections: currentGraphs, cleanGraphProjections: cleanGraphs, missingOrStaleGraphProjections: identities.length-currentGraphs, currentDocuments: identities.length, verifiedCurrentCommittedPointerHistory: verified,
    minimumHistoryCount: minimumHistory, exactSearchDocuments: verified - missingSearch, missingOrMismatchedSearch: missingSearch,
    rawContentOrIdentitiesLogged: false, actualHideReopenEvidence: 'prior_app_separate_user_response', actualGraphUI: 'NOT_RUN', readOnlyObserver: true };
  await writeFile('.tasks/task0003-manual-editor-readback.json', JSON.stringify(result, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
  console.log(JSON.stringify(result));
}
await main().catch(error => { console.error(`OWNED_READBACK_FAILED code=${/^[A-Z_]+$/.test(error?.code ?? '') ? error.code : 'OBSERVATION_FAILED'}`); process.exitCode = 1; });
