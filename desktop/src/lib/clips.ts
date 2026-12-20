import { shallowRef } from "vue";
import { api } from "@/api/client";

export interface Clip {
  clipId: number | string;
  title: string;
  playerId?: string;
  trackIds?: (number | string)[];
  previewUrl?: string;
  thumbnail?: string;
  cover?: { uri?: string };
}

export interface VideoSource {
  url: string;
  format: "MP4" | "HLS";
}

export const lyricsClip = shallowRef<{ track: string; source: VideoSource }>();

export function clipStream(clip: Clip) {
  if (!clip.playerId) throw new Error("Клип недоступен");
  return api.section<VideoSource>("clipStream", String(clip.playerId));
}

export function normalizeClips(result: unknown): Clip[] {
  const rows = Array.isArray(result) ? result : (result as { items?: unknown[] })?.items;
  if (!Array.isArray(rows)) return [];
  const unique = new Map<string, Clip>();
  for (const row of rows) {
    const clip = row?.data?.clip ?? row?.clip ?? row;
    if (clip?.clipId) unique.set(String(clip.clipId), clip);
  }
  return [...unique.values()];
}
