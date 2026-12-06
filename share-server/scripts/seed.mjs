import { readFile } from "node:fs/promises";
import { basename, extname } from "node:path";
import { parseArgs } from "node:util";

import { DEFAULT_TOKEN } from "../src/config.mjs";

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    server: {
      type: "string",
      default: process.env.SHARE_SERVER || "http://127.0.0.1:8787",
    },
    token: {
      type: "string",
      default: process.env.SHARE_TOKEN || DEFAULT_TOKEN,
    },
    title: { type: "string" },
    artist: { type: "string", default: "mashiro" },
    album: { type: "string", default: "Демо-альбом" },
    cover: { type: "string" },
    source: { type: "string", default: "" },
    duration: { type: "string", default: "0" },
    codec: { type: "string", default: "mp3" },
  },
});

const file = positionals[0];
if (!file) {
  console.error(
    "Использование: node scripts/seed.mjs <audio-файл> [--cover обложка] [--title название]",
  );
  process.exit(1);
}

const server = values.server.replace(/\/+$/, "");
const token = values.token.trim();
const audio = await readFile(file);
const title = values.title || basename(file, extname(file));

const headers = { Authorization: `Bearer ${token}` };

const created = await fetch(`${server}/api/tracks`, {
  method: "POST",
  headers: { ...headers, "Content-Type": "application/json" },
  body: JSON.stringify({
    title,
    artist: values.artist,
    album: values.album,
    duration: Number(values.duration) || 0,
    sourceUrl: values.source,
  }),
});

if (!created.ok) {
  throw new Error(`create failed: ${created.status} ${await created.text()}`);
}

const track = await created.json();

const audioResponse = await fetch(
  `${server}/api/tracks/${track.id}/audio?codec=${encodeURIComponent(values.codec)}`,
  { method: "PUT", headers, body: audio },
);

if (!audioResponse.ok) {
  throw new Error(
    `audio upload failed: ${audioResponse.status} ${await audioResponse.text()}`,
  );
}

if (values.cover) {
  const cover = await readFile(values.cover);
  const coverResponse = await fetch(
    `${server}/api/tracks/${track.id}/cover`,
    {
      method: "PUT",
      headers: {
        ...headers,
        "Content-Type": coverType(extname(values.cover)),
      },
      body: cover,
    },
  );
  if (!coverResponse.ok) {
    throw new Error(
      `cover upload failed: ${coverResponse.status} ${await coverResponse.text()}`,
    );
  }
}

console.log(track.url);

function coverType(extension) {
  switch (extension.toLowerCase()) {
    case ".png":
      return "image/png";
    case ".webp":
      return "image/webp";
    case ".gif":
      return "image/gif";
    case ".svg":
      return "image/svg+xml";
    default:
      return "image/jpeg";
  }
}
