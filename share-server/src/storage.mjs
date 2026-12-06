import { randomBytes } from "node:crypto";
import { access, mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

async function exists(path) {
  try {
    await access(path);
    return true;
  } catch {
    return false;
  }
}

export function createStorage(config) {
  const tracksDir = join(config.dataDir, "tracks");
  const trackDir = (id) => join(tracksDir, id);
  const metaPath = (id) => join(trackDir(id), "meta.json");
  const audioPath = (id) => join(trackDir(id), "audio");
  const coverPath = (id) => join(trackDir(id), "cover");

  async function init() {
    await mkdir(tracksDir, { recursive: true });
  }

  async function readMeta(id) {
    try {
      return JSON.parse(await readFile(metaPath(id), "utf8"));
    } catch {
      return null;
    }
  }

  async function writeMeta(id, meta) {
    const target = metaPath(id);
    const temp = `${target}.tmp`;
    await writeFile(temp, JSON.stringify(meta, null, 2));
    await rename(temp, target);
  }

  async function newId() {
    for (let attempt = 0; attempt < 20; attempt += 1) {
      const id = randomBytes(9).toString("base64url");
      if (!(await exists(trackDir(id)))) return id;
    }
    throw new Error("could not allocate share id");
  }

  async function create(fields) {
    const id = await newId();
    await mkdir(trackDir(id), { recursive: true });
    await writeMeta(id, {
      id,
      ...fields,
      codec: null,
      cover: false,
      coverType: null,
      audio: false,
      createdAt: Date.now(),
    });
    return id;
  }

  async function saveAudio(id, body, codec) {
    const meta = await readMeta(id);
    if (!meta) return null;
    const target = audioPath(id);
    const temp = `${target}.part`;
    await writeFile(temp, body);
    await rename(temp, target);
    meta.audio = true;
    meta.codec = codec;
    meta.bytes = body.length;
    await writeMeta(id, meta);
    return meta;
  }

  async function saveCover(id, body, contentType) {
    const meta = await readMeta(id);
    if (!meta) return null;
    const target = coverPath(id);
    const temp = `${target}.part`;
    await writeFile(temp, body);
    await rename(temp, target);
    meta.cover = true;
    meta.coverType = contentType;
    await writeMeta(id, meta);
    return meta;
  }

  async function remove(id) {
    await rm(trackDir(id), { recursive: true, force: true });
  }

  return {
    init,
    readMeta,
    create,
    saveAudio,
    saveCover,
    remove,
    audioPath,
    coverPath,
  };
}
