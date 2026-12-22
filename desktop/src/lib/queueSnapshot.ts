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

export interface RemoteQueue {
  ids: string[];
  index: number;
  tracks: Track[];
}

export function restoreQueue(queue: RemoteQueue) {
  const byId = new Map(queue.tracks.map(track => [track.id, track]));
  const tracks: Track[] = [];
  let index = 0;
  queue.ids.forEach((id, i) => {
    const track = byId.get(id);
    if (!track || track.available === false) return;
    if (i < queue.index) index++;
    tracks.push(track);
  });
  if (!tracks.length) throw new Error("В очереди нет доступных треков");
  return { tracks, index: Math.min(index, tracks.length - 1) };
}
