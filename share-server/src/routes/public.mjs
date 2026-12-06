import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { join } from "node:path";

import { HttpError, parseRange, requestBaseUrl, sendHtml } from "../http.mjs";
import { audioInfo, downloadName } from "../media.mjs";
import { renderLandingPage } from "../pages/landing.mjs";
import { renderTrackPage } from "../pages/track.mjs";

export function createPublicRoutes({ config, storage }) {
  async function serveTrackPage(req, res, id) {
    const meta = await storage.readMeta(id);
    if (!meta || !meta.audio) {
      throw new HttpError(404, "Такой ссылки нет.");
    }
    const html = renderTrackPage(meta, requestBaseUrl(req, config));
    if (req.method === "HEAD") {
      res.writeHead(200, { "Content-Type": "text/html; charset=utf-8" });
      return res.end();
    }
    sendHtml(res, 200, html);
  }

  async function serveAudio(req, res, id, attachment) {
    const meta = await storage.readMeta(id);
    if (!meta) throw new HttpError(404, "Такой ссылки нет.");

    const path = storage.audioPath(id);
    let info;
    try {
      info = await stat(path);
    } catch {
      throw new HttpError(404, "Такой ссылки нет.");
    }

    const audio = audioInfo(meta.codec);
    const name = downloadName(meta);
    const encoded = encodeURIComponent(name);
    const headers = {
      "Content-Type": audio.mime,
      "Accept-Ranges": "bytes",
      "Cache-Control": "public, max-age=31536000, immutable",
      "X-Content-Type-Options": "nosniff",
      "Content-Disposition": `${attachment ? "attachment" : "inline"}; filename="${name.replace(/[^\x20-\x7E]/g, "_")}"; filename*=UTF-8''${encoded}`,
    };

    const range = parseRange(req.headers.range, info.size);
    if (range?.invalid) {
      res.writeHead(416, { "Content-Range": `bytes */${info.size}` });
      return res.end();
    }

    if (range) {
      headers["Content-Range"] = `bytes ${range.start}-${range.end}/${info.size}`;
      headers["Content-Length"] = range.end - range.start + 1;
      res.writeHead(206, headers);
      if (req.method === "HEAD") return res.end();
      createReadStream(path, { start: range.start, end: range.end })
        .on("error", () => res.destroy())
        .pipe(res);
      return;
    }

    headers["Content-Length"] = info.size;
    res.writeHead(200, headers);
    if (req.method === "HEAD") return res.end();
    createReadStream(path)
      .on("error", () => res.destroy())
      .pipe(res);
  }

  async function serveCover(req, res, id) {
    const meta = await storage.readMeta(id);
    if (!meta?.cover) throw new HttpError(404, "Такой ссылки нет.");

    const path = storage.coverPath(id);
    let info;
    try {
      info = await stat(path);
    } catch {
      throw new HttpError(404, "Такой ссылки нет.");
    }

    res.writeHead(200, {
      "Content-Type": meta.coverType || "image/jpeg",
      "Content-Length": info.size,
      "Cache-Control": "public, max-age=31536000, immutable",
      "X-Content-Type-Options": "nosniff",
    });
    if (req.method === "HEAD") return res.end();
    createReadStream(path)
      .on("error", () => res.destroy())
      .pipe(res);
  }

  async function serveIcon(req, res, file) {
    const path = join(config.publicDir, file);
    let info;
    try {
      info = await stat(path);
    } catch {
      throw new HttpError(404, "not found");
    }

    res.writeHead(200, {
      "Content-Type": "image/png",
      "Content-Length": info.size,
      "Cache-Control": "public, max-age=86400",
      "X-Content-Type-Options": "nosniff",
    });
    if (req.method === "HEAD") return res.end();
    createReadStream(path)
      .on("error", () => res.destroy())
      .pipe(res);
  }

  async function handle(req, res, url) {
    const path = url.pathname;

    const asset = /^\/(icon|favicon)\.png$/.exec(path);
    if (asset && (req.method === "GET" || req.method === "HEAD")) {
      return serveIcon(req, res, asset[1] === "icon" ? "icon.png" : "favicon.png");
    }

    if (path === "/" && (req.method === "GET" || req.method === "HEAD")) {
      const html = renderLandingPage();
      if (req.method === "HEAD") {
        res.writeHead(200, { "Content-Type": "text/html; charset=utf-8" });
        return res.end();
      }
      return sendHtml(res, 200, html);
    }

    const page = /^\/t\/([^/]+)$/.exec(path);
    if (page && (req.method === "GET" || req.method === "HEAD")) {
      if (!config.idPattern.test(page[1])) {
        throw new HttpError(404, "Такой ссылки нет.");
      }
      return serveTrackPage(req, res, page[1]);
    }

    const audio = /^\/t\/([^/]+)\/audio$/.exec(path);
    if (audio && (req.method === "GET" || req.method === "HEAD")) {
      if (!config.idPattern.test(audio[1])) {
        throw new HttpError(404, "Такой ссылки нет.");
      }
      return serveAudio(req, res, audio[1], false);
    }

    const download = /^\/t\/([^/]+)\/download$/.exec(path);
    if (download && (req.method === "GET" || req.method === "HEAD")) {
      if (!config.idPattern.test(download[1])) {
        throw new HttpError(404, "Такой ссылки нет.");
      }
      return serveAudio(req, res, download[1], true);
    }

    const cover = /^\/t\/([^/]+)\/cover$/.exec(path);
    if (cover && (req.method === "GET" || req.method === "HEAD")) {
      if (!config.idPattern.test(cover[1])) {
        throw new HttpError(404, "Такой ссылки нет.");
      }
      return serveCover(req, res, cover[1]);
    }

    throw new HttpError(404, "Такой ссылки нет.");
  }

  return { handle };
}
