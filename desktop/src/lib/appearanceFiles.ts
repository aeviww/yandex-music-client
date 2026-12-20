import { reactive } from "vue";

export type Asset = "marker" | "background" | "font";
export const assets = reactive<Partial<Record<Asset, string>>>({});

const database = new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open("mashiro-appearance", 1);
  request.onupgradeneeded = () => request.result.createObjectStore("files");
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

export const fontFamily = "MashiroLocalFont";
let currentFont: FontFace | undefined;

async function apply(key: Asset, file?: File) {
  if (key === "font") {
    const next = file ? await new FontFace(fontFamily, await file.arrayBuffer()).load() : undefined;
    if (currentFont) document.fonts.delete(currentFont);
    if (next) document.fonts.add(next);
    currentFont = next;
    assets.font = file?.name;
    return;
  }
  const old = assets[key];
  if (old) URL.revokeObjectURL(old);
  assets[key] = file ? URL.createObjectURL(file) : undefined;
}

export async function saveAsset(key: Asset, file?: File) {
  if (file && file.size > 25 * 1024 * 1024) throw new Error("Файл больше 25 МБ");
  if (key === "font" && file) await new FontFace(fontFamily, await file.arrayBuffer()).load();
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
    if (request.result) void apply(key, request.result).catch(console.warn);
  };
}

void restore("marker").catch(console.warn);

void restore("background").catch(console.warn);

void restore("font").catch(console.warn);
