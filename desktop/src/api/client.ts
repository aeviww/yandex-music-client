import { translateLines } from "@/lib/translate";
import { convertFileSrc, isTauri, invoke } from "@tauri-apps/api/core";
import type {
  AiArtistResult,
  AiTrackResult,
  AlbumBrief,
  AlbumPage,
  ArtistPage,
  ConcertBrief,
  ConcertLocation,
  ConcertPage,
  NeuroItem,
  NeuroStream,
  FeedbackPayload,
  GeniusArtist,
  GeniusHit,
  GeniusPersonHit,
  GeniusSong,
  LrcLyrics,
  LyricLineHit,
  Lyrics,
  Playlist,
  PlaylistMembership,
  PresencePayload,
  PresenceStatus,
  PlayEventV2,
  Quality,
  Profile,
  SearchResult,
  Station,
  StationInfo,
  StatsSnapshot,
  StatsTrackMeta,
  Stream,
  Track,
  TrackInfo,
  Trailer,
  WaveResponse,
  WheelItem,
} from "./types";

export class ApiError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ApiError";
  }
}

// Images rendered by the WebView also need the native domain check.
function routeImages(result: unknown): void {
  if (!result || typeof result !== "object") return;
  for (const [key, value] of Object.entries(result)) {
    if (typeof value === "string" && ["image", "art", "image_url", "map_image_url"].includes(key) && /^https?:\/\//i.test(value)) {
      (result as Record<string, unknown>)[key] = convertFileSrc(value, "mshimage");
    } else if (typeof value === "object") routeImages(value);
  }
}

async function call<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    const result = await invoke<T>(cmd, args);
    if (isTauri() && /genius|concert|lyric_line/.test(cmd)) routeImages(result);
    return result;
  } catch (e) {
    throw new ApiError(typeof e === "string" ? e : "Ошибка вызова ядра");
  }
}

export const api = {
  deviceQueue: <T>(uid: number, request: Record<string, unknown>) => {
    const device = localStorage.getItem("queueDevice") || crypto.randomUUID();
    localStorage.setItem("queueDevice", device);
    return call<T>("device_queue", { uid, device, request });
  },
  pinnedTracks: (uid: number, change?: [string, string, boolean]) =>
    call<Track[]>("pinned_tracks", { uid, change }),
  setPin: (kind: "artist" | "wave", id: string, pinned: boolean) =>
    call<void>("set_music_pin", { kind, id, pinned }),
  section: <T>(section: string, id = "") =>
    call<T>("music_section", { section, id }),
  restore: (legacy: string | null) => call<boolean>("auth_restore", { legacy }),
  geniusRestore: (legacy: string | null) => call<string | null>("genius_restore", { legacy }),
  geniusSave: (token: string) => call<void>("genius_save", { token }),
  login: (token: string) => call<Profile>("auth_login", { token }),
  me: () => call<Profile>("auth_me"),
  logout: () => call<void>("auth_logout"),

  wave: (opts?: {
    station?: string;
    sessionId?: string;
    queue?: string[];
    seeds?: string[];
    trackToStartFrom?: string;
  }) => {
    const args: Record<string, unknown> = {};
    if (opts?.station) args.station = opts.station;
    if (opts?.sessionId) args.session = opts.sessionId;
    if (opts?.queue?.length) args.queue = opts.queue;
    if (opts?.seeds?.length) args.seeds = opts.seeds;
    if (opts?.trackToStartFrom) args.trackToStartFrom = opts.trackToStartFrom;
    return call<WaveResponse>("get_wave", args);
  },

  wheel: () => call<WheelItem[]>("get_wheel"),

  artist: (id: string) => call<ArtistPage>("get_artist", { id }),

  artistTracks: (id: string) => call<Track[]>("get_artist_tracks", { id }),

  concertsFeed: (locations?: number[] | null) =>
    call<ConcertBrief[]>("get_concerts_feed", {
      locations: locations && locations.length ? locations : null,
    }),
  concertLocations: () => call<ConcertLocation[]>("get_concert_locations"),
  artistConcerts: (id: string) =>
    call<ConcertBrief[]>("get_artist_concerts", { id }),

  concert: (id: string, artistId?: string | null) =>
    call<ConcertPage>("get_concert", { id, artistId: artistId ?? null }),

  aiCheckArtists: (ids: string[]) =>
    call<AiArtistResult[]>("ai_check_artists", { ids }),

  aiCheckTracks: (ids: string[]) =>
    call<AiTrackResult[]>("ai_check_tracks", { ids }),

  album: (id: string) => call<AlbumPage>("get_album", { id }),

  trailer: (kind: string, id: string, uid: number | null = null) =>
    call<Trailer>("get_trailer", { kind, id, uid }),

    newReleases: () => call<AlbumBrief[]>("get_new_releases"),

    neuroItems: () => call<NeuroItem[]>("get_neuro_items"),

    neuroStream: (station: string) => call<NeuroStream>("get_neuro_stream", { station }),

  searchLine: (query: string, providers: string[]) => call<LyricLineHit[]>("search_lyric_line", { query, providers }),

  search: (text: string) => call<SearchResult>("search_tracks", { text }),

  likedTracks: () => call<Track[]>("get_liked_tracks"),

  likedIds: () => call<string[]>("get_liked_ids"),

  dislikedIds: () => call<string[]>("get_disliked_ids"),

  setLike: (id: string, remove: boolean) =>
    call<boolean>("set_like", { id, remove }),

  setDislike: (id: string, remove: boolean) =>
    call<boolean>("set_dislike", { id, remove }),

  playlistAdd: (kind: number | string, id: string, album: string, at = 0) =>
    call<boolean>("playlist_add_track", { kind: Number(kind), id, album, at }),

  playlistAddTracks: (kind: number, tracks: [string, string][]) =>
    call<boolean>("playlist_add_tracks", { kind: Number(kind), tracks }),

  playlistRemove: (
    kind: number | string,
    id: string,
    album: string,
    at: number,
  ) =>
    call<boolean>("playlist_remove_track", {
      kind: Number(kind),
      id,
      album,
      at,
    }),

  playlistMove: (kind: number, expected: string[], from: number, to: number) =>
    call<boolean>("playlist_move_track", { kind, expected, from, to }),

  localLibrary: (action: "read" | "scan" | "add" | "remove", remove?: string) =>
    call<{ tracks: Track[]; folders: string[]; skipped: number }>("local_library", { action, remove }),
  localAudio: (id: string) => call<string>("local_audio", { id }),

  download: (
    id: string,
    name: string,
    quality: Quality = "lossless",
    dir?: string | null,
  ) => call<string>("download_track", { id, name, quality, dir: dir || null }),

  shareTrack: (input: {
    id: string;
    title: string;
    artist: string;
    album: string;
    cover: string;
    duration: number;
    source: string;
    server: string;
    token: string;
  }) => call<string>("share_track", input),

  defaultDownloadDir: () => call<string>("default_download_dir"),

  downloadImage: (url: string, name: string) =>
    call<string>("download_image", { url, name }),

  findLocalTrack: (id: string, dir?: string | null, includePlaylists = false) =>
    call<string | null>("find_local_track", { id, dir: dir || null, includePlaylists }),

  removeLocalTrack: (id: string, dir?: string | null) =>
    call<boolean>("remove_local_track", { id, dir: dir || null }),

  downloadsInfo: (dir?: string | null) =>
    call<[number, number]>("downloads_info", { dir: dir || null }),

  stations: () => call<Station[]>("get_stations"),

  stationInfo: (station?: string) =>
    call<StationInfo>("station_info", { station: station || null }),

  setStationSettings: (payload: {
    station: string;
    language?: string | null;
    moodEnergy?: string | null;
    diversity?: string | null;
  }) => call<{ ok: boolean }>("set_station_settings", { payload }),

  sendFeedback: (payload: FeedbackPayload) =>
    call<{ ok: boolean }>("wave_feedback", {
      payload: {
        timestamp: payload.timestamp ?? new Date().toISOString(),
        ...payload,
      },
    }),

  searchSuggest: (text: string) => call<string[]>("search_suggest", { text }),

  similarTracks: (id: string) => call<Track[]>("get_similar_tracks", { id }),

  playlistRecommendations: (kind: number | string) =>
    call<Track[]>("playlist_recommendations", { kind: Number(kind) }),

  playlists: () => call<Playlist[]>("get_playlists"),

  playlistCreate: (title: string, isPublic = false) =>
    call<Playlist>("playlist_create", { title, public: isPublic }),

  playlistRename: (kind: number | string, title: string) =>
    call<boolean>("playlist_rename", { kind: Number(kind), title }),

  playlistSetVisibility: (kind: number | string, isPublic: boolean) =>
    call<boolean>("playlist_set_visibility", {
      kind: Number(kind),
      public: isPublic,
    }),

  playlistDelete: (kind: number | string) =>
    call<boolean>("playlist_delete", { kind: Number(kind) }),

  playlistClear: (kind: number | string) =>
    call<number>("playlist_clear", { kind: Number(kind) }),

  playlistTracks: (kind: number | string) =>
    call<Track[]>("get_playlist_tracks", { kind: Number(kind) }),

  playlistMemberships: (kinds: number[]) =>
    call<PlaylistMembership[]>("playlist_memberships", { kinds }),

  track: (id: string) => call<Track>("get_track", { id }),

  trackInfo: (id: string) => call<TrackInfo>("get_track_info", { id }),

  stream: (id: string, quality: Quality | "smart_preview" = "lossless") =>
    call<Stream>("get_stream", { id, quality }),

  prefetchStream: (url: string) => call<void>("prefetch_stream", { url }),

  clearStreamCache: () => call<void>("clear_stream_cache"),

  lyrics: (id: string) => call<Lyrics>("get_lyrics", { id }),

  translateLines,

  updateDiscordPresence: (payload: PresencePayload) =>
    call<void>("update_discord_presence", { payload }),

  clearDiscordPresence: () => call<void>("clear_discord_presence"),

  discordPresenceStatus: () => call<PresenceStatus>("discord_presence_status"),

  reconnectDiscordPresence: (applicationId: string) =>
    call<PresenceStatus>("reconnect_discord_presence", { applicationId }),

  validateDiscordApp: (applicationId: string) =>
    call<string>("validate_discord_app", { applicationId }),

  setTrayTooltip: (text: string) => call<void>("set_tray_tooltip", { text }),

  setCloseToTray: (enabled: boolean) =>
    call<void>("set_close_to_tray", { enabled }),

  hideToTray: () => call<void>("hide_to_tray"),

  showFromTray: () => call<void>("show_from_tray"),

  quitApp: () => call<void>("quit_app"),

  setGlobalHotkeys: (
    bindings: Array<{ action: string; accelerator: string }>,
  ) => call<string[]>("set_global_hotkeys", { bindings }),

  clearGlobalHotkeys: () => call<void>("clear_global_hotkeys"),

  enterMiniPlayer: (width?: number, height?: number) =>
    call<void>("enter_mini_player", {
      width: width ?? null,
      height: height ?? null,
    }),

  resizeMiniPlayer: (width: number, height: number) =>
    call<void>("resize_mini_player", { width, height }),

  exitMiniPlayer: () => call<void>("exit_mini_player"),

  exportTextFile: (name: string, content: string, dir?: string | null) =>
    call<string>("export_text_file", { name, content, dir: dir || null }),

  readTextFile: (path: string) => call<string>("read_text_file", { path }),

  openExternal: (url: string) => call<void>("open_external", { url }),

  geniusCheck: (token: string) => call<string>("genius_check", { token }),

  geniusSearchPeople: (token: string, query: string) =>
    call<GeniusPersonHit[]>("genius_search_people", { token, query }),

  geniusSearch: (token: string, query: string) =>
    call<GeniusHit[]>("genius_search", { token, query }),

  geniusSong: (token: string, id: number) =>
    call<GeniusSong>("genius_song", { token, id }),

  geniusLookup: (token: string, title: string, artist: string, force = false) =>
    call<GeniusSong | null>("genius_lookup", { token, title, artist, force }),

  geniusArtist: (token: string, id: number, force = false) =>
    call<GeniusArtist>("genius_artist", { token, id, force }),

  geniusClearCache: () => call<void>("genius_clear_cache"),

  lrclibLookup: (args: {
    title: string;
    artist: string;
    album?: string | null;
    duration?: number | null;
    force?: boolean;
  }) => call<LrcLyrics | null>("lrclib_lookup", args),

  extraLyrics: (args: {
    source: "netease" | "ovh";
    title: string;
    artist: string;
    duration: number | null;
  }) => call<LrcLyrics | null>("extra_lyrics", args),

  lrclibClearCache: () => call<void>("lrclib_clear_cache"),

  statsLoad: () => call<StatsSnapshot>("stats_load"),

  statsUpsertEvent: (event: PlayEventV2, track: StatsTrackMeta) =>
    call<void>("stats_upsert_event", { event, track }),

  statsImportBatch: (
    events: PlayEventV2[],
    tracks: Record<string, StatsTrackMeta>,
    replace = false,
  ) => call<StatsSnapshot>("stats_import_batch", { events, tracks, replace }),

  statsExportJson: () => call<string>("stats_export_json"),

  statsClear: () => call<void>("stats_clear"),
};
