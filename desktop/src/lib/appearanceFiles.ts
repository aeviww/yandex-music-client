import { reactive } from "vue";

export type Asset = "marker" | "background";
export const assets = reactive<Partial<Record<Asset, string>>>({});

const database = new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open("mashiro-appearance", 1);
  request.onupgradeneeded = () => request.result.createObjectStore("files");
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

async function apply(key: Asset, file?: File) {
  const old = assets[key];
  if (old) URL.revokeObjectURL(old);
  assets[key] = file ? URL.createObjectURL(file) : undefined;
}

export async function saveAsset(key: Asset, file?: File) {
  if (file && file.size > 25 * 1024 * 1024) throw new Error("Файл больше 25 МБ");
  const db = await database;
  const transaction = db.transaction("files", "readwrite");
  const store = transaction.objectStore("files");
  if (file) store.put(file, key);
  else store.delete(key);
  await new Promise<void>((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () => reject(transaction.error);
  });
  await apply(key, file);
}

async function restore(key: Asset) {
  const db = await database;
  const request = db.transaction("files").objectStore("files").get(key);
  request.onsuccess = () => {
    if (request.result) void apply(key, request.result);
  };
}

void restore("marker").catch(console.warn);

void restore("background").catch(console.warn);
