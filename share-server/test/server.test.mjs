import assert from "node:assert/strict";
import { createServer } from "node:http";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { createApp } from "../src/app.mjs";
import { DEFAULT_TOKEN, loadConfig } from "../src/config.mjs";

const PNG = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
  "base64",
);

const TOKEN = "test-token";
const auth = { Authorization: `Bearer ${TOKEN}` };

test("default token matches the desktop app", () => {
  assert.equal(loadConfig({}).token, DEFAULT_TOKEN);
});

test("share server", async (t) => {
  const dataDir = await mkdtemp(join(tmpdir(), "mashiro-share-"));
  const config = loadConfig({
    SHARE_TOKEN: TOKEN,
    DATA_DIR: dataDir,
    PUBLIC_BASE_URL: "",
    PORT: "8787",
  });
  const { handler } = await createApp(config);
  const server = createServer(handler);
  await new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });
  const base = `http://127.0.0.1:${server.address().port}`;

  let id = "";

  try {
    await t.test("health check", async () => {
      const res = await fetch(`${base}/health`);
      assert.equal(res.status, 200);
      assert.deepEqual(await res.json(), { ok: true });
    });

    await t.test("serves the app icon", async () => {
      const icon = await fetch(`${base}/icon.png`);
      assert.equal(icon.status, 200);
      assert.equal(icon.headers.get("content-type"), "image/png");
      assert.ok((await icon.arrayBuffer()).byteLength > 1000);

      const favicon = await fetch(`${base}/favicon.png`);
      assert.equal(favicon.status, 200);
      assert.equal(favicon.headers.get("content-type"), "image/png");
    });

    await t.test("API rejects a missing token", async () => {
      const res = await fetch(`${base}/api/tracks`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: "{}",
      });
      assert.equal(res.status, 401);
      assert.deepEqual(await res.json(), { error: "unauthorized" });
    });

    await t.test("creates a track", async () => {
      const res = await fetch(`${base}/api/tracks`, {
        method: "POST",
        headers: { ...auth, "Content-Type": "application/json" },
        body: JSON.stringify({
          title: "Test Track",
          artist: "Tester",
          album: "Test Album",
          duration: 123,
          sourceUrl: "https://music.yandex.ru/track/1",
        }),
      });
      assert.equal(res.status, 201);
      const created = await res.json();
      assert.match(created.id, config.idPattern);
      assert.equal(created.url, `${base}/t/${created.id}`);
      id = created.id;
    });

    await t.test("track page is unavailable before audio upload", async () => {
      const res = await fetch(`${base}/t/${id}`);
      assert.equal(res.status, 404);
    });

    await t.test("uploads audio", async () => {
      const audio = Buffer.from(Array.from({ length: 256 }, (_, i) => i));
      const res = await fetch(`${base}/api/tracks/${id}/audio?codec=mp3`, {
        method: "PUT",
        headers: { ...auth, "Content-Type": "audio/mpeg" },
        body: audio,
      });
      assert.equal(res.status, 200);
      assert.deepEqual(await res.json(), { ok: true, bytes: 256 });
    });

    await t.test("renders the public page with Open Graph tags", async () => {
      const res = await fetch(`${base}/t/${id}`);
      assert.equal(res.status, 200);
      const html = await res.text();
      assert.match(html, /Test Track/);
      assert.match(html, /Tester/);
      assert.match(html, /og:title/);
      assert.match(html, /og:audio/);
      assert.match(html, /Скачать MP3/);
      assert.match(html, /id="audio"/);
      assert.match(html, /id="play"/);
      assert.match(html, /aria-label="GitHub"/);
      assert.match(html, /\/icon\.png/);
      assert.match(html, /github\.com\/aeviww\/yandex-music-client/);
      assert.doesNotMatch(html, /с тобой поделились/);
    });

    await t.test("landing and 404 pages link to the project", async () => {
      const landing = await fetch(`${base}/`);
      assert.equal(landing.status, 200);
      assert.match(await landing.text(), /github\.com\/aeviww/);

      const missing = await fetch(`${base}/t/missing-track`);
      assert.equal(missing.status, 404);
      assert.match(await missing.text(), /github\.com\/aeviww/);
    });

    await t.test("serves audio metadata and ranges", async () => {
      const head = await fetch(`${base}/t/${id}/audio`, { method: "HEAD" });
      assert.equal(head.status, 200);
      assert.equal(head.headers.get("content-type"), "audio/mpeg");
      assert.equal(head.headers.get("accept-ranges"), "bytes");
      assert.equal(head.headers.get("content-length"), "256");

      const res = await fetch(`${base}/t/${id}/audio`, {
        headers: { Range: "bytes=10-19" },
      });
      assert.equal(res.status, 206);
      assert.equal(res.headers.get("content-range"), "bytes 10-19/256");
      const chunk = Buffer.from(await res.arrayBuffer());
      assert.deepEqual(
        [...chunk],
        [10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
      );
    });

    await t.test("marks the download response as an attachment", async () => {
      const res = await fetch(`${base}/t/${id}/download`, { method: "HEAD" });
      assert.equal(res.status, 200);
      const disposition = res.headers.get("content-disposition") || "";
      assert.match(disposition, /^attachment;/);
      assert.match(disposition, /Tester - Test Track\.mp3/);
    });

    await t.test("uploads a cover and detects its type", async () => {
      const res = await fetch(`${base}/api/tracks/${id}/cover`, {
        method: "PUT",
        headers: { ...auth, "Content-Type": "application/octet-stream" },
        body: PNG,
      });
      assert.equal(res.status, 200);

      const page = await (await fetch(`${base}/t/${id}`)).text();
      assert.match(page, /og:image/);

      const cover = await fetch(`${base}/t/${id}/cover`);
      assert.equal(cover.status, 200);
      assert.equal(cover.headers.get("content-type"), "image/png");
      assert.equal((await cover.arrayBuffer()).byteLength, PNG.length);
    });

    await t.test("deletes a track", async () => {
      const unauthorized = await fetch(`${base}/api/tracks/${id}`, {
        method: "DELETE",
      });
      assert.equal(unauthorized.status, 401);

      const res = await fetch(`${base}/api/tracks/${id}`, {
        method: "DELETE",
        headers: auth,
      });
      assert.equal(res.status, 200);
      assert.deepEqual(await res.json(), { ok: true });

      const page = await fetch(`${base}/t/${id}`);
      assert.equal(page.status, 404);
    });

    await t.test("returns a styled 404 page", async () => {
      const res = await fetch(`${base}/t/missing-track`);
      assert.equal(res.status, 404);
      const html = await res.text();
      assert.match(html, /404/);
      assert.match(html, /Такой ссылки нет/);
    });
  } finally {
    await new Promise((resolve) => server.close(resolve));
    await rm(dataDir, { recursive: true, force: true });
  }
});
