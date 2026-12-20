import type { Track } from "@/api/types";

export function queueSnapshot(queue: Track[], index: number) {
  if (!queue[index] || queue[index].id.startsWith("local:")) return null;
  const tracks = [];
  let position = 0;
  for (const [i, track] of queue.entries()) {
    if (track.id.startsWith("local:")) continue;
    if (i === index) position = tracks.length;
    tracks.push({ id: track.id, albumId: track.album_id ?? undefined });
  }
  return { tracks, index: position };
}
