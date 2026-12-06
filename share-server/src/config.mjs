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
    idPattern: /^[A-Za-z0-9_-]{6,32}$/,
  };
}
