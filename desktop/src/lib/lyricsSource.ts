import { askEnable } from "./network";
import { computed } from "vue";
import { api } from "@/api/client";
import type { Lyrics, Track } from "@/api/types";
import { artistNames } from "@/lib/format";
import { useGeniusStore } from "@/stores/genius";
import type { LyricsSource } from "@/stores/ui/defaults";
import { useUiStore } from "@/stores/ui/index";

export type LyricsOrigin = Exclude<LyricsSource, "auto">;

export interface LyricsResult {
  lyrics: Lyrics;
  origin: LyricsOrigin;
}

export const ORIGIN_LABEL: Record<LyricsOrigin, string> = {
  lrclib: "LRCLIB",
  netease: "NetEase",
  ovh: "Lyrics.ovh",
  genius: "Genius",
  yandex: "Яндекс",
};

export async function ensureLyricsEnabled() {
  const ui = useUiStore();
  if (ui.settings.lyricsProviders.length) return true;
  if (!(await askEnable("lyrics"))) return false;
  ui.set("lyricsProviders", ["yandex"]);
  ui.set("lyricsSource", "auto");
  return true;
}

export function lyricsMode(): LyricsSource {
  return useUiStore().settings.lyricsSource;
}

export const providerOrder: LyricsOrigin[] = ["lrclib","yandex","netease","genius","ovh"];
export function sourceOrder(mode: LyricsSource): LyricsOrigin[] {
  const enabled = useUiStore().settings.lyricsProviders;
  return providerOrder.filter(id=>enabled.includes(id) && (mode==="auto"||mode===id));
}
export const lyricsSources = computed(() => (["auto", ...sourceOrder("auto")] as LyricsSource[]).map(value => ({
  value,
  label: value === "auto" ? "Авто" : ORIGIN_LABEL[value],
})));
export function lyricsCacheKey(id:string,mode:LyricsSource){
  return "lyrics."+id+"."+mode+"."+sourceOrder(mode).join("-");
}

export function hasText(value: Lyrics | null | undefined): value is Lyrics {
  return Boolean(value?.lines?.some((line) => (line.text || "").trim()));
}

function mainArtist(track: Track): string {
  return track.artists?.[0]?.name || artistNames(track.artists || []);
}

async function fromCatalog(
  source: "lrclib" | "netease" | "ovh",
  track: Track,
  force: boolean,
): Promise<Lyrics | null> {
  const query = {
    title: track.title,
    artist: mainArtist(track),
    duration: track.duration_ms ? Math.round(track.duration_ms / 1000) : null,
  };
  const found = source === "lrclib"
    ? await api.lrclibLookup({ ...query, album: track.album_title, force })
    : await api.extraLyrics({ ...query, source });
  if (!found) return null;

  const lyrics: Lyrics = {
    track_id: track.id,
    synced: found.synced,
    lines: found.lines,
    writers: [],
  };
  return hasText(lyrics) ? lyrics : null;
}

async function fromGenius(
  track: Track,
  force: boolean,
): Promise<Lyrics | null> {
  const genius = useGeniusStore();
  if (!genius.ready) return null;

  const lines = await genius.lyricsFor(track, force);
  if (!lines.length) return null;

  const lyrics: Lyrics = {
    track_id: track.id,
    synced: false,
    lines: lines.map((text) => ({ time_ms: 0, text })),
    writers: (genius.song?.credits || [])
      .filter((person) => person.role === "Автор")
      .map((person) => person.name),
  };
  return hasText(lyrics) ? lyrics : null;
}

async function fromYandex(track: Track): Promise<Lyrics | null> {
  const found = await api.lyrics(track.id);
  return hasText(found) ? found : null;
}

export async function loadTrackLyrics(
  track: Track,
  mode: LyricsSource = lyricsMode(),
  force = false,
): Promise<LyricsResult | null> {
  let lastError: unknown = null;
  let plain: LyricsResult | null = null;

  for (const origin of sourceOrder(mode)) {
    if (!useUiStore().settings.lyricsProviders.includes(origin)) continue;
    try {
      if (plain && (origin === "genius" || origin === "ovh")) break;
      const lyrics = origin === "yandex" ? await fromYandex(track)
        : origin === "genius" ? await fromGenius(track, force)
        : await fromCatalog(origin, track, force);
      if (lyrics?.synced) return { lyrics, origin };
      if (lyrics) plain ??= { lyrics, origin };
    } catch (error) {
      lastError = error;
    }
  }

  if (plain) return plain;
  if (lastError) throw lastError;
  return null;
}
