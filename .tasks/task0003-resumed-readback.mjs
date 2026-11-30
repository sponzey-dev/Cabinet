import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { lstat, readFile, readdir, realpath, writeFile } from 'node:fs/promises';
import { basename, dirname, join } from 'node:path';
import { tmpdir } from 'node:os';
import { DatabaseSync } from 'node:sqlite';

const stage = process.argv[2];
assert.match(stage ?? '', /^[a-z][a-z0-9-]{0,53}$/);
const receiptName = process.argv[3] ?? 'task0003-resumed-readiness-release-receipt.json';
assert.match(receiptName, /^task[0-9]{4}-[a-z0-9-]+-receipt\.json$/);
const owner = JSON.parse(await readFile('.tasks/task0002-owned-profile.json', 'utf8'));
const receipt = JSON.parse(await readFile(join('.tasks', receiptName), 'utf8'));
const root = owner.canonical;
assert.equal(dirname(root), await realpath(tmpdir()));
assert.ok(basename(root).startsWith('cabinet-local-acceptance-'));
assert.equal(await realpath(root), root);
const stat = await lstat(root);
assert.ok(stat.isDirectory() && stat.dev === owner.dev && stat.ino === owner.ino && stat.uid === owner.uid && (stat.mode & 0o777) === 0o700);
assert.equal(await readFile(join(root,'.cabinet-local-acceptance'),'utf8'), 'cabinet-local-acceptance-v1\n');
assert.equal(owner.process?.appDigest, receipt.appDigest);
assert.equal(owner.process?.sourceFingerprint, receipt.sourceFingerprint);
process.kill(owner.process.pid, 0);
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const hex = s => Buffer.from(s).toString('hex');
const checksum = value => {
  let sum = 0xcbf29ce484222325n;
  for (const byte of Buffer.from(value)) sum = BigInt.asUintN(64, (sum ^ BigInt(byte)) * 0x100000001b3n);
  return sum.toString(16).padStart(16, '0');
};
async function optionalText(path) {
  try {
    const entry = await lstat(path);
    assert.ok(entry.isFile() && !entry.isSymbolicLink() && entry.size <= 1024 * 1024);
    return await readFile(path, 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') return undefined;
    throw error;
  }
}
const segment = s => [...Buffer.from(s)].map(x => /[a-zA-Z0-9_-]/.test(String.fromCharCode(x)) ? String.fromCharCode(x) : '~' + x.toString(16).padStart(2, '0')).join('');
const fields = s => Object.fromEntries(s.trimEnd().split('\n').map(line => [line.slice(0,line.indexOf('=')), line.slice(line.indexOf('=')+1)]));
const workspace = 'workspace-1', ws = hex(workspace);
const current = join(root,'authoring-current',workspace,'documents/by-id');
const ids = await readdir(current).catch(error => { if (error.code === 'ENOENT') return []; throw error; });
assert.ok(ids.length <= 12);
const results = [];
const db = new DatabaseSync(join(root,'search-projection.sqlite'),{readOnly:true});
try {
  for(const id of ids) {
    const body = await readFile(join(current,id,'body.md'));
    const meta = fields(await readFile(join(current,id,'metadata.txt'),'utf8'));
    assert.equal(meta.id,id);
    const pointer = fields(await readFile(join(root,'document-current-pointers',ws,hex(id),'current.pointer'),'utf8'));
    const version = Buffer.from(pointer.version,'hex').toString('utf8');
    const directory = join(root,'document-versions',workspace,'documents',id);
    const history = (await readFile(join(directory,'history.txt'),'utf8')).trimEnd().split('\n');
    const snapshot = await readFile(join(directory,'snapshots',segment(version),'body.md'));
    const fts = db.prepare('SELECT title,body FROM search_fts WHERE workspace=? AND document=?').all(workspace,id);
    const graph = (await optionalText(join(root,'graph-projections',ws,hex(id)+'.snapshot')) ?? '').trimEnd().split('\n');
    const graphChecksumMatches = graph[0] === 'schema\t1' && graph[1] === 'checksum\t' + checksum(graph.slice(2).join('\n') + '\n');
    const graphNodes = new Map(graph.filter(line => line.startsWith('node\t')).map(line => {
      const [,kind, key] = line.split('\t'); return [key, kind];
    }));
    const outbound = graph.filter(line => line.startsWith('edge\tdocument_link\t')).map(line => line.split('\t')).filter(edge => edge[3] === hex(id));
    const inboxText = await optionalText(join(root,'capture-note','inbox',ws,hex(id)+'.json'));
    const inbox = inboxText === undefined ? undefined : JSON.parse(inboxText);
    if (inbox) assert.ok(inbox.schema_version === 1 && inbox.facts.document_id === id && ['pending','processed'].includes(inbox.status));
    const text = body.toString('utf8');
    results.push({ idHash:hash(id), titleHash:hash(meta.title), bytes:body.length, bodyHash:hash(body), historyCount:history.length,
      historyMatches:history.at(-1)===version && new Set(history).size===history.length,
      snapshotMatches:snapshot.equals(body), ftsMatches:fts.length===1 && fts[0].title===meta.title && fts[0].body===text,
      graphMatches:graphChecksumMatches && graph.includes('revision\t'+hex(version)) && graph.includes('status\tclean') && graph.includes('center\t'+hex(id)),
      graphResolvedOutgoing:outbound.filter(edge => graphNodes.get(edge[4]) === 'document').length,
      graphUnresolvedOutgoing:outbound.filter(edge => graphNodes.get(edge[4]) === 'unresolved_link').length,
      inboxState:inbox?.status ?? null,
      capturedTwoLines:text.split('\n')[0] === '새 입력 인수' && text.split('\n')[1] === '한글 조합 확인',
      exactTagLine:text.split('\n').includes('#인수/하위 검증 태그'),
      exactEscapedLiteral:text.split('\n').includes('\\#리터럴 검증'),
      exactFallbackBlocks:text.includes('> [!NOTE]\n> 원문 폴백 검증') && text.includes('```text\n원문 코드 검증\n```'),
      exactEscapedQuote:text.includes('> \\[!NOTE]\n> 원문 폴백 검증'),
      calloutFixtureTitle:meta.title === '원문 보존 검증',
      editedOrdinaryParagraph:text.split('\n').includes('일반 문단 편집 확인완료'),
      ordinaryParagraph:text.split('\n').includes('일반 문단 편집 확인'),
      hasAppliedMarker:text.includes('원문 적용 확인'), hasLiteralTag:text.includes('\n#인수/하위'), knownLinkCount:text.split('[[인수 기준선]]').length-1 });
  }
  assert.equal(db.prepare('PRAGMA quick_check').get().quick_check,'ok');
} finally { db.close(); }
const result = { stage, sourceFingerprint:receipt.sourceFingerprint, appDigest:receipt.appDigest, pid:owner.process.pid, documents:results };
await writeFile('.tasks/task0003-resumed-'+stage+'-readback.json',JSON.stringify(result,null,2)+'\n',{flag:'wx',mode:0o600});
console.log(JSON.stringify(result));
