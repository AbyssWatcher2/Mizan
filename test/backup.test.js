import assert from 'node:assert/strict';
import test from 'node:test';
import { decryptBackup, encryptBackup, isEncryptedBackup, readBackup } from '../dist/backup.js';
import { emptyLedger, validLedger } from '../dist/model.js';

test('an encrypted backup requires the correct password and round-trips the ledger', async () => {
  const original = emptyLedger();
  original.notes['2026-11'] = 'Sample note';
  const password = 'a long test passphrase';
  const exported = await encryptBackup(original,password);
  assert.equal(exported.includes('Sample note'),false);
  const envelope = await readBackup(new Blob([exported]));
  assert.equal(isEncryptedBackup(envelope),true);
  await assert.rejects(decryptBackup(envelope,'a different test passphrase'),/Couldn’t unlock/);
  assert.deepEqual(await decryptBackup(envelope,password),original);
  assert.deepEqual(await readBackup(new Blob([JSON.stringify(original)])),original);
});

test('oversized backups are refused before the file is read', async () => {
  await assert.rejects(readBackup({size:48 * 1024 * 1024 + 1,text:() => assert.fail('Oversized file should not be read')}),/48 MiB/);
});

test('validation checks optional transaction fields before accepting a backup', () => {
  const ledger = emptyLedger();
  const transfer = {id:'transfer',name:'Payment',type:'transfer',amount:10000,date:'2026-11-29',account:'cash',to:'card',note:'',project:''};
  ledger.transactions.push(transfer);
  assert.equal(validLedger(ledger),true);
  transfer.parts = 'incomplete split';
  assert.equal(validLedger(ledger),false);
  delete transfer.parts;
  transfer.created = 'November';
  assert.equal(validLedger(ledger),false);
  delete transfer.created;
  transfer.due = '2026-12-01';
  assert.equal(validLedger(ledger),false);
});
