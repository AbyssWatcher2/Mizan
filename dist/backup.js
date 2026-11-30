const backupFormat = 'mizan-encrypted-backup';
const backupVersion = 1;
const maxBackupBytes = 48 * 1024 * 1024;
const encoder = new TextEncoder();
const backupContext = encoder.encode('Mizan encrypted backup v1');

export async function readBackup(file) {
  if (!file?.size) throw new Error('Choose a Mizan backup file.');
  if (file.size > maxBackupBytes) throw new Error('A backup file can be up to 48 MiB.');
  try { return JSON.parse(await file.text()); }
  catch { throw new Error('Choose a readable Mizan JSON backup.'); }
}

export const isEncryptedBackup = backup => backup?.format === backupFormat;

function base64(bytes) {
  let text = '';
  for (let index = 0; index < bytes.length; index += 8192) {
    text += String.fromCharCode(...bytes.subarray(index,index + 8192));
  }
  return btoa(text);
}

function decodeBase64(text) {
  if (typeof text !== 'string' || text.length > maxBackupBytes) throw new Error();
  return Uint8Array.from(atob(text),char => char.charCodeAt(0));
}

async function backupKey(password, salt, usage) {
  const material = await crypto.subtle.importKey('raw',encoder.encode(password),'PBKDF2',false,['deriveKey']);
  return crypto.subtle.deriveKey(
    {name:'PBKDF2',hash:'SHA-256',iterations:600000,salt},
    material,{name:'AES-GCM',length:256},false,[usage],
  );
}

export async function encryptBackup(ledger, password) {
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const key = await backupKey(password,salt,'encrypt');
  const cipher = await crypto.subtle.encrypt(
    {name:'AES-GCM',iv,additionalData:backupContext},key,encoder.encode(JSON.stringify(ledger)),
  );
  return JSON.stringify({
    format:backupFormat,version:backupVersion,salt:base64(salt),iv:base64(iv),ciphertext:base64(new Uint8Array(cipher)),
  });
}

export async function decryptBackup(backup, password) {
  try {
    if (backup.version !== backupVersion) throw new Error();
    const salt = decodeBase64(backup.salt);
    const iv = decodeBase64(backup.iv);
    const ciphertext = decodeBase64(backup.ciphertext);
    if (salt.length !== 16 || iv.length !== 12 || ciphertext.length <= 16) throw new Error();
    const key = await backupKey(password,salt,'decrypt');
    const plain = await crypto.subtle.decrypt({name:'AES-GCM',iv,additionalData:backupContext},key,ciphertext);
    return JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(plain));
  } catch { throw new Error('Couldn’t unlock this backup. Check the password and file.'); }
}
