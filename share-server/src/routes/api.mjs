import { isAuthorized } from "../auth.mjs";
import {
  HttpError,
  readBody,
  readJson,
  requestBaseUrl,
  sendJson,
} from "../http.mjs";
import { detectImageType } from "../media.mjs";
import {
  clientIp,
  createAmountLimiter,
  createCountLimiter,
} from "../rateLimit.mjs";

function text(value, limit = 300) {
  return String(value ?? "").replace(/\s+/g, " ").trim().slice(0, limit);
}

function httpUrl(value) {
  try {
    const url = new URL(String(value || ""));
    return url.protocol === "http:" || url.protocol === "https:"
      ? url.toString()
      : "";
  } catch {
    return "";
  }
}

function duration(value) {
  const seconds = Math.round(Number(value) || 0);
  return Math.max(0, Math.min(seconds, 24 * 60 * 60));
}

function tooManyRequests(res, result) {
  res.setHeader("Retry-After", String(result.retryAfter || 60));
  throw new HttpError(429, "Слишком много запросов. Попробуй позже.");
}

export function createApiRoutes({ config, storage }) {
  const apiLimit = createCountLimiter(config.rateLimit.api);
  const createLimit = createCountLimiter(config.rateLimit.create);
  const uploadLimit = createCountLimiter(config.rateLimit.upload);
  const uploadBytesLimit = createAmountLimiter(config.rateLimit.uploadBytes);

  async function createTrack(req, res, ip) {
    const limit = createLimit.take(ip);
    if (!limit.ok) tooManyRequests(res, limit);

    const body = await readJson(req);
    const id = await storage.create({
      title: text(body.title) || "Без названия",
      artist: text(body.artist),
      album: text(body.album),
      duration: duration(body.duration),
      sourceUrl: httpUrl(body.sourceUrl),
    });
    sendJson(res, 201, {
      id,
      url: `${requestBaseUrl(req, config)}/t/${id}`,
    });
  }

  async function uploadAudio(req, res, url, id, ip) {
    const limit = uploadLimit.take(ip);
    if (!limit.ok) tooManyRequests(res, limit);

    const declared = Number(req.headers["content-length"] || 0);
    if (declared > 0) {
      const quota = uploadBytesLimit.take(ip, declared);
      if (!quota.ok) tooManyRequests(res, quota);
    }

    const body = await readBody(req, config.maxAudioBytes);
    if (!body.length) throw new HttpError(400, "Пустой файл");

    if (!(declared > 0)) {
      const quota = uploadBytesLimit.take(ip, body.length);
      if (!quota.ok) tooManyRequests(res, quota);
    }
    const codec = text(url.searchParams.get("codec"), 40) || "mp3";
    const meta = await storage.saveAudio(id, body, codec);
    if (!meta) throw new HttpError(404, "Трек не найден");
    sendJson(res, 200, { ok: true, bytes: body.length });
  }

  async function uploadCover(req, res, id) {
    const type = String(req.headers["content-type"] || "")
      .split(";")[0]
      .trim();
    const body = await readBody(req, config.maxCoverBytes);
    if (!body.length) throw new HttpError(400, "Пустой файл");
    const contentType = detectImageType(
      body,
      type.startsWith("image/") ? type : "image/jpeg",
    );
    const meta = await storage.saveCover(id, body, contentType);
    if (!meta) throw new HttpError(404, "Трек не найден");
    sendJson(res, 200, { ok: true, bytes: body.length });
  }

  async function deleteTrack(res, id) {
    const meta = await storage.readMeta(id);
    if (!meta) throw new HttpError(404, "Трек не найден");
    await storage.remove(id);
    sendJson(res, 200, { ok: true });
  }

  async function handle(req, res, url) {
    const ip = clientIp(req, config);
    const limit = apiLimit.take(ip);
    if (!limit.ok) tooManyRequests(res, limit);

    if (!isAuthorized(req, config.token)) {
      throw new HttpError(401, "unauthorized");
    }

    const path = url.pathname;

    if (req.method === "POST" && path === "/api/tracks") {
      return createTrack(req, res, ip);
    }

    const audio = /^\/api\/tracks\/([^/]+)\/audio$/.exec(path);
    if (req.method === "PUT" && audio) {
      if (!config.idPattern.test(audio[1])) throw new HttpError(400, "bad id");
      return uploadAudio(req, res, url, audio[1], ip);
    }

    const cover = /^\/api\/tracks\/([^/]+)\/cover$/.exec(path);
    if (req.method === "PUT" && cover) {
      if (!config.idPattern.test(cover[1])) throw new HttpError(400, "bad id");
      return uploadCover(req, res, cover[1]);
    }

    const track = /^\/api\/tracks\/([^/]+)$/.exec(path);
    if (req.method === "DELETE" && track) {
      if (!config.idPattern.test(track[1])) throw new HttpError(400, "bad id");
      return deleteTrack(res, track[1]);
    }

    throw new HttpError(404, "not found");
  }

  return { handle };
}
