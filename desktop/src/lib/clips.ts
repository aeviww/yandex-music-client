import { shallowRef } from "vue";
import { api } from "@/api/client";

import type { Clip } from "./clipMetadata";
export { normalizeClips, type Clip } from "./clipMetadata";

export interface VideoSource {
  url: string;
  format: "MP4" | "HLS";
}

export const lyricsClip = shallowRef<{ track: string; source: VideoSource }>();

export function clipStream(clip: Clip) {
  if (!clip.playerId) throw new Error("Клип недоступен");
  return api.section<VideoSource>("clipStream", String(clip.playerId));
}
