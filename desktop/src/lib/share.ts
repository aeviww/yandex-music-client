import { reactive } from "vue";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import { artistNames } from "@/lib/format";
import { trackUrl } from "@/lib/links";

const STORAGE_KEY = "mashiro.share";
const MODE_KEY = "mashiro.share.mode";

export const DEFAULT_SHARE_SERVER = "https://share.aevi.lol";
// Должен совпадать с SHARE_TOKEN по умолчанию в share-server.
export const DEFAULT_SHARE_TOKEN = "msh_5f9c162abf1dbac1f6c083530588f423df600b7b";

const ENV_SERVER = (
  (import.meta.env.VITE_SHARE_SERVER as string | undefined) || ""
).trim();
const ENV_TOKEN = (
  (import.meta.env.VITE_SHARE_TOKEN as string | undefined) || ""
).trim();

export type ShareConfig = {
  server: string;
  token: string;
};

export type ShareMode = "ask" | "yandex" | "mp3";

export function normalizeShareServer(value: string): string {
  const raw = value.trim().replace(/\/+$/, "");
  if (!raw) return "";
  return /^https?:\/\//i.test(raw) ? raw : `https://${raw}`;
}

export function readShareConfig(): ShareConfig {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const saved = JSON.parse(raw) as Partial<ShareConfig>;
      const server = normalizeShareServer(saved.server || "");
      const token = (saved.token || "").trim();
      if (server || token) {
        return {
          server: server || ENV_SERVER || DEFAULT_SHARE_SERVER,
          token: token || ENV_TOKEN || DEFAULT_SHARE_TOKEN,
        };
      }
    }
  } catch {
    // Ignore broken localStorage entries and fall back to the defaults.
  }
  return {
    server: ENV_SERVER || DEFAULT_SHARE_SERVER,
    token: ENV_TOKEN || DEFAULT_SHARE_TOKEN,
  };
}

export function writeShareConfig(config: ShareConfig): void {
  localStorage.setItem(
    STORAGE_KEY,
    JSON.stringify({
      server: normalizeShareServer(config.server),
      token: config.token.trim(),
    }),
  );
}

export function readShareMode(): ShareMode {
  try {
    const raw = localStorage.getItem(MODE_KEY);
    return raw === "yandex" || raw === "mp3" ? raw : "ask";
  } catch {
    return "ask";
  }
}

export function writeShareMode(mode: ShareMode): void {
  try {
    if (mode === "ask") localStorage.removeItem(MODE_KEY);
    else localStorage.setItem(MODE_KEY, mode);
  } catch {
    // Ignore storage failures; the dialog still works without remembering.
  }
}

export const shareDialog = reactive({
  open: false,
  track: null as Track | null,
  server: "",
  token: "",
  mode: "mp3" as Exclude<ShareMode, "ask">,
  remember: false,
  advanced: false,
  busy: false,
  error: "",
  link: "",
});

export function openShareDialog(track: Track, error = ""): void {
  const config = readShareConfig();
  const savedMode = readShareMode();
  shareDialog.track = track;
  shareDialog.server = config.server;
  shareDialog.token = config.token;
  shareDialog.mode = savedMode === "yandex" ? "yandex" : "mp3";
  shareDialog.remember = false;
  shareDialog.advanced = false;
  shareDialog.busy = false;
  shareDialog.error = error;
  shareDialog.link = "";
  shareDialog.open = true;
}

export function closeShareDialog(): void {
  shareDialog.open = false;
  shareDialog.busy = false;
}

export async function shareTrackToServer(
  track: Track,
  config: ShareConfig,
): Promise<string> {
  const server = normalizeShareServer(config.server);
  if (!server) {
    throw new Error("Укажи адрес сайта в настройках «Поделиться»");
  }
  const token = config.token.trim();
  if (!token) throw new Error("Укажи ключ доступа в настройках «Поделиться»");

  return api.shareTrack({
    id: track.id,
    title: track.title,
    artist: artistNames(track.artists),
    album: track.album_title || "",
    cover: track.cover_url_large || track.cover_url || "",
    duration: Math.round((track.duration_ms || 0) / 1000),
    source: trackUrl(track),
    server,
    token,
  });
}
