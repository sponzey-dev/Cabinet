import assert from 'node:assert/strict';
import { constants } from 'node:fs';
import { copyFile, lstat, readFile, unlink, writeFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { basename, isAbsolute } from 'node:path';

// Recover only the absent, disposable acceptance fixture. Never recreate its old path.
const recordPath = '.tasks/task0002-owned-profile.json';
const archivedRecord = '.tasks/task0003-unavailable-profile-record.json';
const info = await lstat(recordPath);
assert.ok(info.isFile() && !info.isSymbolicLink() && info.nlink === 1);
assert.equal(info.uid, process.getuid());
assert.equal(info.mode & 0o777, 0o600);
const bytes = await readFile(recordPath);
const owner = JSON.parse(bytes.toString('utf8'));
assert.equal(owner.kind, 'owned-synthetic-local-acceptance-v1');
assert.equal(owner.process.pid, 28355);
assert.equal(owner.process.appDigest, '25ae21808caf2edfc2235c6d6bca358ee6efa59d82c8dd8c9c82124678e1e513');
assert.ok(isAbsolute(owner.canonical) && basename(owner.canonical).startsWith('cabinet-local-acceptance-'));
await assert.rejects(lstat(owner.canonical), { code: 'ENOENT' });
assert.throws(() => process.kill(owner.process.pid, 0), { code: 'ESRCH' });
const processes = execFileSync('ps', ['-axo', 'comm'], { encoding: 'utf8' }).split('\n').map(line => basename(line.trim()));
assert.equal(processes.filter(name => name === 'cabinet-desktop-shell').length, 0);
const verification = JSON.parse(await readFile('.tasks/task0003-recovery-environment.json', 'utf8'));
assert.equal(verification.currentSourceAppDmgIdentity, 'PASS');
assert.equal(verification.appDigest, owner.process.appDigest);
await copyFile(recordPath, archivedRecord, constants.COPYFILE_EXCL);
assert.ok((await readFile(archivedRecord)).equals(bytes));
await unlink(recordPath);
await writeFile('.tasks/task0003-recovery-record-transition.json', JSON.stringify({
  oldRecordPreserved: true, oldProfileAbsent: true, oldProcessAbsent: true,
  oldRunnerHandleMissing: true, oldProfileContentsRecreated: false,
  personalDataAccessed: false, normalQuitAcceptance: 'NOT_ASSESSED',
  next: 'existing helper creates a new owned synthetic fixture',
}, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
console.log('acceptance_record_archived=true old_profile_absent=true old_process_absent=true personal_data_accessed=false');
