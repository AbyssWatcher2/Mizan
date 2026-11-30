const id = 'personal';
const objectStore = 'ledgers';

export function openLedgerDatabase(oldValue) {
  return new Promise((resolve,reject) => {
    const request = indexedDB.open('mizan-v2',1);
    request.onupgradeneeded = () => request.result.createObjectStore(objectStore);
    request.onblocked = () => reject(new Error('Close other Mizan tabs before upgrading storage.'));
    request.onerror = () => reject(request.error);
    request.onsuccess = () => {
      const db = request.result;
      const tx = db.transaction(objectStore,'readwrite');
      const store = tx.objectStore(objectStore);
      const read = store.get(id);
      read.onsuccess = () => {
        if (read.result === undefined && oldValue !== null) store.put(oldValue,id);
      };
      tx.oncomplete = () => resolve({db,raw:read.result ?? oldValue});
      tx.onabort = () => {db.close(); reject(tx.error);};
    };
  });
}

export function readLedgerDatabase(db) {
  return new Promise((resolve,reject) => {
    const request = db.transaction(objectStore).objectStore(objectStore).get(id);
    request.onsuccess = () => resolve(request.result ?? null);
    request.onerror = () => reject(request.error);
  });
}

export function writeLedgerDatabase(db,expected,value) {
  return new Promise((resolve,reject) => {
    const tx = db.transaction(objectStore,'readwrite');
    const store = tx.objectStore(objectStore);
    let stale = false;
    const read = store.get(id);
    read.onsuccess = () => {
      stale = (read.result ?? null) !== expected;
      if (stale) tx.abort();
      else store.put(value,id);
    };
    tx.onabort = () => reject(stale ? new Error('The ledger changed in another tab. Reopen the form before saving.') : tx.error);
    tx.oncomplete = () => resolve();
  });
}
