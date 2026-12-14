import type { Track } from "@/api/types";

const MUSIC_BASE = "https://music.yandex.ru";

export function trackUrl(track: Pick<Track, "id" | "album_id">): string {
  return track.album_id
    ? `${MUSIC_BASE}/album/${track.album_id}/track/${track.id}`
    : `${MUSIC_BASE}/track/${track.id}`;
}

export function albumUrl(id: string | number): string {
  return `${MUSIC_BASE}/album/${id}`;
}

export function artistUrl(id: string | number): string {
  return `${MUSIC_BASE}/artist/${id}`;
}

export function playlistUrl(
  kind: string | number,
  ownerUid?: string | number | null,
): string {
  return ownerUid
    ? `${MUSIC_BASE}/users/${ownerUid}/playlists/${kind}`
    : `${MUSIC_BASE}/playlists/${kind}`;
}
