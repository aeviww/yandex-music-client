import type { LyricLineHit, Track } from "@/api/types";
import { normalize } from "./quickSearch";

const words = (value: string) => normalize(value).replace(/[^\p{L}\p{N}]+/gu, " ").trim();

export function validLine(query: string) {
  return words(query).includes(" ") && Array.from(query.trim()).length <= 160;
}

export function highlightLine(fragment: string, query: string) {
  const pattern = words(query).split(" ").map(word => word.replaceAll("е", "[её]")).join("[^\\p{L}\\p{N}]+");
  const match = new RegExp(pattern, "iu").exec(fragment);
  if (!match) return { before: fragment, match: "", after: "" };
  return {
    before: fragment.slice(0, match.index),
    match: match[0],
    after: fragment.slice(match.index + match[0].length),
  };
}

function title(value: string) {
  return words(value.replace(/(?:\s+|\s*[(\[])(?:feat|ft)\.?\s+.+$/i, ""));
}

export function matchRecording(hit: LyricLineHit, tracks: Track[]) {
  const name = title(hit.title);
  const artist = words(hit.artist);
  if (!name || !artist) return null;
  const contributors = hit.artist.split(/\s+(?:&|feat\.?|ft\.?)\s+|,\s+/i).map(words).filter(Boolean);
  let best: Track | null = null;
  let score = -Infinity;
  for (const track of tracks) {
    if (!track.available || title(track.title) !== name) continue;
    const performers = track.artists.map(a => words(a.name)).filter(Boolean);
    const exact = performers.includes(artist) || performers.join(" ") === artist;
    if (!exact && !performers.some(name => contributors.includes(name))) continue;
    const diff = hit.duration_ms && track.duration_ms ? Math.abs(hit.duration_ms - track.duration_ms) : null;
    if (diff !== null && diff > 15000) continue;
    const rank = (exact ? 20 : 0) - (diff === null ? 16 : diff / 1000);
    if (rank > score) {
      best = track;
      score = rank;
    }
  }
  return best;
}

export type LineResult = LyricLineHit & {
  track: Track | null;
  status: "loading" | "ready" | "error";
};

export async function resolveLines(
  rows: LineResult[],
  search: (query: string) => Promise<{ tracks: Track[] }>,
  current: () => boolean,
) {
  let index = 0;
  async function worker() {
    while (current() && index < rows.length) {
      const row = rows[index++];
      try {
        const result = await search(row.artist + " " + row.title);
        if (!current()) return;
        row.track = matchRecording(row, result.tracks);
        row.status = "ready";
      } catch {
        if (current()) row.status = "error";
      }
    }
  }
  await Promise.all([worker(), worker()]);
}
