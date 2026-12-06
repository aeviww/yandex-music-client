import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const SRC_DIR = dirname(fileURLToPath(import.meta.url));

export const ROOT = resolve(SRC_DIR, "..");

// Должен совпадать с DEFAULT_SHARE_TOKEN в desktop/src/lib/share.ts.
export const DEFAULT_TOKEN = "msh_5f9c162abf1dbac1f6c083530588f423df600b7b";

function positiveInt(value, fallback) {
  const number = Number(value);
  return Number.isFinite(number) && number > 0 ? Math.floor(number) : fallback;
}

function nonNegativeInt(value, fallback) {
  if (value === undefined || value === null || String(value).trim() === "") {
    return fallback;
  }
  const number = Number(value);
  return Number.isFinite(number) && number >= 0 ? Math.floor(number) : fallback;
}

const MINUTE = 60 * 1000;
const HOUR = 60 * MINUTE;

export function loadConfig(env = process.env) {
  const envToken = (env.SHARE_TOKEN || "").trim();
  return {
    host: (env.HOST || "0.0.0.0").trim(),
    port: positiveInt(env.PORT, 8787),
    dataDir: resolve(env.DATA_DIR || join(ROOT, "data")),
    token: envToken || DEFAULT_TOKEN,
    usingDefaultToken: !envToken,
    publicBase: (env.PUBLIC_BASE_URL || "").trim().replace(/\/+$/, ""),
    publicDir: join(ROOT, "public"),
    trustProxy: env.TRUST_PROXY === "1",
    maxAudioBytes: positiveInt(env.MAX_UPLOAD_MB, 80) * 1024 * 1024,
    maxCoverBytes: 5 * 1024 * 1024,
    retentionDays: nonNegativeInt(env.RETENTION_DAYS, 3),
    idPattern: /^[A-Za-z0-9_-]{6,32}$/,
    rateLimit: {
      api: {
        windowMs: MINUTE,
        max: nonNegativeInt(env.RATE_LIMIT_API_PER_MIN, 120),
      },
      create: {
        windowMs: HOUR,
        max: nonNegativeInt(env.RATE_LIMIT_CREATES_PER_HOUR, 60),
      },
      upload: {
        windowMs: HOUR,
        max: nonNegativeInt(env.RATE_LIMIT_UPLOADS_PER_HOUR, 60),
      },
      uploadBytes: {
        windowMs: HOUR,
        max:
          nonNegativeInt(env.RATE_LIMIT_UPLOAD_MB_PER_HOUR, 500) * 1024 * 1024,
      },
    },
  };
}
