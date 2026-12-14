import type { Track } from "@/api/types";

export const normalize = (value: string) => value.normalize("NFKC").toLowerCase().replaceAll("ё", "е");

export function matchTracks(tracks: Track[], query: string, limit = Infinity) {
  const words = normalize(query).trim().split(/\s+/);
  const hits: Track[] = [];
  const seen = new Set<string>();
  for (const track of tracks) {
    if (seen.has(track.id)) continue;
    const label = normalize([track.title, track.album_title, ...track.artists.map(a => a.name)].join(" "));
    if (!words.every(word => label.includes(word))) continue;
    seen.add(track.id);
    hits.push(track);
    if (hits.length >= limit) break;
  }
  return hits;
}
