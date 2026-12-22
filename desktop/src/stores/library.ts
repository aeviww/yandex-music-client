import { askText } from "@/lib/dialogs";
import { playlistEntries, reconcile, type PendingChange } from "@/lib/queuePlaylist";
import { defineStore } from "pinia";
import { Notify } from "quasar";
import { api } from "@/api/client";
import { readCache, writeCache } from "@/lib/cache";
import { useAuthStore } from "@/stores/auth";
import type { AlbumPage, Playlist, Track } from "@/api/types";

export interface LikedAlbum {
  id: string;
  title: string;
  cover_url: string | null;
  year: number | null;
  artists: string;
  track_count: number;
  liked_at: number;
}

interface LibraryState {
  likedIds: string[];
  dislikedIds: string[];
  membership: Record<number, string[]>;
  membershipAt: number;
  membershipLoading: boolean;
  likedAlbums: LikedAlbum[];
  playlists: Playlist[];
  pinned: number[];
  hidden: number[];
  storageUid: number | null;
  storageBound: boolean;
  savingQueue: boolean;
  pendingChanges: PendingChange[];
  recovering: boolean;
  moving: boolean;
  loading: boolean;
}

const PIN_BASE = "mashiro.pinned";
const HIDE_BASE = "mashiro.hiddenPlaylists";
const ALBUM_KEY = "mashiro.likedAlbums";

function scopedKey(base: string, uid: number | null): string {
  return uid === null ? base : `${base}.${uid}`;
}

function readLikedAlbums(uid: number): LikedAlbum[] {
  try {
    const raw = localStorage.getItem(scopedKey(ALBUM_KEY, uid));
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is LikedAlbum =>
        Boolean(item) && typeof (item as LikedAlbum).id === "string",
    );
  } catch {
    return [];
  }
}

function readKinds(key: string): number[] {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.map((v) => Number(v)).filter((v) => Number.isFinite(v));
  } catch {
    return [];
  }
}

function writeKinds(key: string, kinds: number[]): boolean {
  try {
    localStorage.setItem(key, JSON.stringify(kinds));
    return true;
  } catch {
    return false;
  }
}

function notifyError(e: unknown, fallback: string) {
  Notify.create({
    type: "negative",
    message: e instanceof Error ? e.message : fallback,
  });
}

export const useLibraryStore = defineStore("library", {
  state: (): LibraryState => ({
    likedIds: [],
    dislikedIds: [],
    membership: {},
    membershipAt: 0,
    membershipLoading: false,
    likedAlbums: [],
    playlists: [],
    pinned: [],
    hidden: [],
    storageUid: null,
    storageBound: false,
    savingQueue: false,
    pendingChanges: [],
    recovering: false,
    moving: false,
    loading: false,
  }),

  getters: {
    liked: (s) => (id: string) => s.likedIds.includes(id),
    disliked: (s) => (id: string) => s.dislikedIds.includes(String(id)),
    inPlaylist: (s) => (kind: number, trackId: string) =>
      (s.membership[Number(kind)] || []).includes(String(trackId)),
    playlistsWithTrack: (s) => (trackId: string) =>
      Object.keys(s.membership)
        .map((key) => Number(key))
        .filter((kind) => (s.membership[kind] || []).includes(String(trackId))),
    albumLiked: (s) => (id: string) =>
      s.likedAlbums.some((album) => album.id === String(id)),
    sortedLikedAlbums: (s) =>
      [...s.likedAlbums].sort((a, b) => (b.liked_at || 0) - (a.liked_at || 0)),
    ownPlaylists: (s) => s.playlists,
    isPinned: (s) => (kind: number | string) => s.pinned.includes(Number(kind)),
    isHidden: (s) => (kind: number | string) => s.hidden.includes(Number(kind)),
    pinKey: (s) => scopedKey(PIN_BASE, s.storageUid),
    hideKey: (s) => scopedKey(HIDE_BASE, s.storageUid),
    sortedPlaylists: (s) => {
      const rank = (kind: number) => {
        const at = s.pinned.indexOf(Number(kind));
        return at === -1 ? s.pinned.length + 1 : at;
      };
      return [...s.playlists].sort((a, b) => rank(a.kind) - rank(b.kind));
    },
    visiblePlaylists(s): Playlist[] {
      return this.sortedPlaylists.filter(
        (pl: Playlist) => !s.hidden.includes(Number(pl.kind)),
      );
    },
    hiddenPlaylists(s): Playlist[] {
      return this.sortedPlaylists.filter((pl: Playlist) =>
        s.hidden.includes(Number(pl.kind)),
      );
    },
  },

  actions: {
    bindAccount(uid: number | null) {
      if (this.storageBound && this.storageUid === uid) return;
      this.storageUid = uid;
      this.loading = false;
      this.membershipLoading = false;
      this.membership = {};
      this.membershipAt = 0;
      this.playlists = [];
      this.likedIds = [];
      this.dislikedIds = [];
      this.likedAlbums = uid ? readLikedAlbums(uid) : [];
      this.pendingChanges = [];
      if (uid) {
        try {
          const pending = JSON.parse(localStorage.getItem("mashiro.pending." + uid) || "[]");
          if (Array.isArray(pending)) this.pendingChanges = pending;
        } catch {}
      }
      this.storageBound = true;
      if (uid === null) {
        this.pinned = [];
        this.hidden = [];
        return;
      }

      const pinKey = scopedKey(PIN_BASE, uid);
      const hideKey = scopedKey(HIDE_BASE, uid);
      const savedPinned = readKinds(pinKey);
      const savedHidden = readKinds(hideKey);

      let pinned = savedPinned;
      if (!localStorage.getItem(pinKey)) {
        const legacy = readKinds(PIN_BASE);
        if (legacy.length && writeKinds(pinKey, legacy)) pinned = legacy;
      }

      let hidden = savedHidden;
      if (!localStorage.getItem(hideKey)) {
        const legacy = readKinds(HIDE_BASE);
        const kinds = this.playlists.map((pl) => Number(pl.kind));
        const hidesEverything = kinds.every((kind) => legacy.includes(kind));
        if (legacy.length && kinds.length > 0 && !hidesEverything) {
          if (writeKinds(hideKey, legacy)) hidden = legacy;
        }
      }

      this.pinned = pinned;
      this.hidden = hidden;
    },

    ensureAccount() {
      if (this.storageBound) return;
      const uid = Number(useAuthStore().profile?.uid);
      this.bindAccount(Number.isFinite(uid) && uid > 0 ? uid : null);
    },

    async init() {
      const uid = useAuthStore().profile?.uid ?? null;
      this.bindAccount(uid);
      if (!uid || this.loading) return;
      this.loading = true;
      const [ids, disliked, playlists] = await Promise.all([
        api.likedIds().catch(() => [] as string[]),
        api.dislikedIds().catch(() => [] as string[]),
        api.playlists().catch(() => null),
      ]);
      if (uid !== this.storageUid) return;
      this.likedIds = ids;
      this.dislikedIds = disliked.map((id) => String(id));
      if (playlists) {
        this.playlists = playlists;
        writeCache("home.playlists", playlists);
      } else if (!this.playlists.length) {
        this.playlists = readCache<Playlist[]>("home.playlists") ?? [];
      }
      this.loading = false;
    },

    persistLikedAlbums(onError = notifyError) {
      try {
        localStorage.setItem(scopedKey(ALBUM_KEY, this.storageUid), JSON.stringify(this.likedAlbums));
        return true;
      } catch (error) {
        onError(error, "Не удалось сохранить любимые альбомы");
        return false;
      }
    },

    toggleAlbumLike(album: AlbumPage) {
      const id = String(album.id);
      const already = this.likedAlbums.some((item) => item.id === id);
      if (already) {
        this.likedAlbums = this.likedAlbums.filter((item) => item.id !== id);
      } else {
        const entry: LikedAlbum = {
          id,
          title: album.title,
          cover_url: album.cover_url,
          year: album.year,
          artists: album.artists.map((artist) => artist.name).join(", "),
          track_count: album.tracks.length,
          liked_at: Date.now(),
        };
        this.likedAlbums = [entry, ...this.likedAlbums];
      }
      this.persistLikedAlbums();
      Notify.create({
        message: already
          ? "Убрал альбом из коллекции"
          : "Альбом добавлен в коллекцию",
      });
      return !already;
    },

    removeAlbumLike(id: string, onError = notifyError) {
      this.likedAlbums = this.likedAlbums.filter(
        (item) => item.id !== String(id),
      );
      this.persistLikedAlbums(onError);
    },

    togglePin(kind: number | string, onError = notifyError) {
      this.ensureAccount();
      const id = Number(kind);
      if (this.pinned.includes(id))
        this.pinned = this.pinned.filter((v) => v !== id);
      else this.pinned = [...this.pinned, id];
      if (!writeKinds(this.pinKey, this.pinned)) {
        onError(null, "Не удалось сохранить закреплённые");
        return;
      }
      Notify.create({
        message: this.pinned.includes(id)
          ? "Закрепил плейлист"
          : "Открепил плейлист",
      });
    },

    toggleHidden(kind: number | string, onError = notifyError) {
      this.ensureAccount();
      const id = Number(kind);
      const wasHidden = this.hidden.includes(id);
      this.hidden = wasHidden
        ? this.hidden.filter((v) => v !== id)
        : [...this.hidden, id];

      if (!wasHidden && this.pinned.includes(id)) {
        this.pinned = this.pinned.filter((v) => v !== id);
        writeKinds(this.pinKey, this.pinned);
      }

      if (!writeKinds(this.hideKey, this.hidden)) {
        onError(null, "Не удалось сохранить скрытые плейлисты");
        return;
      }

      Notify.create({
        message: wasHidden ? "Вернул плейлист в коллекцию" : "Спрятал плейлист",
      });
    },

    async refreshPlaylists() {
      const uid = this.storageUid;
      const list = await api.playlists().catch(() => null);
      if (list && uid === this.storageUid) this.playlists = list;
    },

    rememberChange(kind: number, change?: PendingChange) {
      this.pendingChanges = this.pendingChanges.filter(item => item.kind !== kind);
      if (change) this.pendingChanges.push(change);
      if (!this.storageUid) return;
      try {
        localStorage.setItem("mashiro.pending." + this.storageUid, JSON.stringify(this.pendingChanges));
      } catch {
        Notify.create({ message: "История операций доступна только до перезапуска" });
      }
    },

    async recover(change: PendingChange) {
      if (this.recovering || this.savingQueue || !this.storageUid) return;
      const uid = this.storageUid;
      this.recovering = true;
      try {
        const list = await api.playlistTracks(change.kind);
        if (uid !== this.storageUid) return;
        const status = reconcile(change, list.map(t => t.id));
        if (status === "conflict") {
          Notify.create({ message: "Состав плейлиста изменился. Проверь его вручную." });
          return;
        }
        if (status === "retry") {
          if (change.type === "queue") await api.playlistAddTracks(change.kind, change.tracks);
          else await api.playlistMove(change.kind, change.before, change.from, change.to);
        }
        if (uid !== this.storageUid) return;
        const fresh = status === "done" ? list : await api.playlistTracks(change.kind);
        if (uid !== this.storageUid) return;
        if (reconcile(change, fresh.map(t => t.id)) !== "done") {
          Notify.create({ message: "Сервер пока не подтвердил изменения" });
          return;
        }
        this.rememberChange(change.kind);
        this.membershipAt = 0;
        writeCache("playlist." + change.kind, fresh);
        this.membership[change.kind] = fresh.map(track => track.id);
        await this.refreshPlaylists();
        Notify.create({ message: "Изменения подтверждены" });
        window.dispatchEvent(new CustomEvent("playlist-restored", { detail: change.kind }));
      } catch (e) {
        notifyError(e, "Не удалось проверить плейлист");
      } finally {
        this.recovering = false;
      }
    },

    async saveQueue(queue: Track[]) {
      if (this.savingQueue) return;
      const tracks = playlistEntries(queue);
      if (!tracks.length) {
        Notify.create({ message: "В очереди нет треков Яндекс Музыки" });
        return;
      }
      this.savingQueue = true;
      try {
        const title = await askText({
          title: "Сохранить очередь",
          message: `В приватный плейлист добавлено треков: ${tracks.length}.`,
          placeholder: "Название плейлиста",
          value: "Очередь · " + new Date().toLocaleDateString("ru-RU"),
        });
        if (!title) return;
        const created = await api.playlistCreate(title, false);
        this.playlists.unshift(created);
        this.rememberChange(created.kind, { type: "queue", kind: created.kind, title, tracks });
        try {
          await api.playlistAddTracks(created.kind, tracks);
          this.rememberChange(created.kind);
        } catch {
          Notify.create({
            type: "negative",
            message: `Плейлист «${created.title}» создан, но добавление треков не подтверждено. Проверь плейлист.`,
          });
          return;
        }
        const playlist = this.playlists.find((item) => item.kind === created.kind);
        if (playlist) playlist.track_count = tracks.length;
        this.membership[created.kind] = tracks.map(([id]) => id);
        Notify.create({ message: `Сохранено в «${created.title}» - ${tracks.length}` });
      } catch (e) {
        notifyError(e, "Не удалось создать плейлист");
      } finally {
        this.savingQueue = false;
      }
    },

    async createPlaylist(title: string, isPublic = false, onError = notifyError) {
      try {
        const created = await api.playlistCreate(title, isPublic);
        this.playlists = [created, ...this.playlists];
        Notify.create({ message: `Создал «${created.title}»` });
        return created;
      } catch (e) {
        onError(e, "Не удалось создать плейлист");
        return null;
      }
    },

    async renamePlaylist(kind: number, title: string, onError = notifyError) {
      try {
        await api.playlistRename(kind, title);
        const target = this.playlists.find((p) => p.kind === kind);
        if (target) target.title = title.trim();
        Notify.create({ message: "Переименовал плейлист" });
        return true;
      } catch (e) {
        onError(e, "Не удалось переименовать");
        return false;
      }
    },

    async setPlaylistPublic(kind: number, isPublic: boolean, onError = notifyError) {
      try {
        await api.playlistSetVisibility(kind, isPublic);
        Notify.create({
          message: isPublic
            ? "Плейлист теперь публичный"
            : "Плейлист теперь личный",
        });
        return true;
      } catch (e) {
        onError(e, "Не удалось изменить доступ");
        return false;
      }
    },

    async deletePlaylist(kind: number, onError = notifyError) {
      try {
        await api.playlistDelete(kind);
        this.playlists = this.playlists.filter((p) => p.kind !== kind);
        this.pinned = this.pinned.filter((v) => v !== Number(kind));
        this.hidden = this.hidden.filter((v) => v !== Number(kind));
        writeKinds(this.pinKey, this.pinned);
        writeKinds(this.hideKey, this.hidden);
        Notify.create({ message: "Удалил плейлист" });
        return true;
      } catch (e) {
        onError(e, "Не удалось удалить плейлист");
        return false;
      }
    },

    async clearPlaylist(kind: number, onError = notifyError) {
      try {
        const removed = await api.playlistClear(kind);
        const target = this.playlists.find((p) => p.kind === kind);
        if (target) target.track_count = 0;
        this.membership[kind] = [];
        Notify.create({
          message: removed ? `Убрал треков: ${removed}` : "Плейлист и так пуст",
        });
        return true;
      } catch (e) {
        onError(e, "Не удалось очистить плейлист");
        return false;
      }
    },

    async toggleLike(track: Track) {
      if (track.id.startsWith("local:")) {
        Notify.create({ message: "Оценки доступны для треков Яндекс Музыки" });
        return;
      }
      this.dislikedIds = this.dislikedIds.filter(
        (id) => id !== String(track.id),
      );
      const isLiked = this.likedIds.includes(track.id);
      try {
        await api.setLike(track.id, isLiked);
        if (isLiked)
          this.likedIds = this.likedIds.filter((id) => id !== track.id);
        else this.likedIds = [track.id, ...this.likedIds];
        Notify.create({
          message: isLiked
            ? "Убрал из «Мне нравится»"
            : "Добавил в «Мне нравится»",
        });
      } catch (e) {
        notifyError(e, "Не удалось изменить оценку");
      }
    },

    async dislike(track: Track) {
      if (track.id.startsWith("local:")) {
        Notify.create({ message: "Оценки доступны для треков Яндекс Музыки" });
        return;
      }
      const already = this.dislikedIds.includes(String(track.id));
      try {
        await api.setDislike(track.id, already);
        this.likedIds = this.likedIds.filter((id) => id !== track.id);
        this.dislikedIds = already
          ? this.dislikedIds.filter((id) => id !== String(track.id))
          : [...this.dislikedIds, String(track.id)];
        Notify.create({
          message: already ? "Снял «Не нравится»" : "Отметил «Не нравится»",
        });
      } catch (e) {
        notifyError(e, "Не удалось отметить трек");
      }
    },

    async loadMembership(force = false) {
      if (this.membershipLoading) return;
      const fresh = Date.now() - this.membershipAt < 60_000;
      if (!force && fresh && Object.keys(this.membership).length) return;
      const kinds = this.playlists.map((item) => Number(item.kind));
      if (!kinds.length) return;
      const uid = this.storageUid;
      this.membershipLoading = true;
      try {
        const rows = await api.playlistMemberships(kinds);
        if (uid !== this.storageUid) return;
        const next: Record<number, string[]> = {};
        for (const row of rows) {
          next[Number(row.kind)] = row.track_ids.map((id) => String(id));
        }
        this.membership = next;
        this.membershipAt = Date.now();
      } catch {
      } finally {
        if (uid === this.storageUid) this.membershipLoading = false;
      }
    },

    markInPlaylist(kind: number, trackId: string, present: boolean) {
      const key = Number(kind);
      const ids = this.membership[key] || [];
      if (present) {
        if (!ids.includes(String(trackId))) {
          this.membership = {
            ...this.membership,
            [key]: [String(trackId), ...ids],
          };
        }
        return;
      }
      this.membership = {
        ...this.membership,
        [key]: ids.filter((id) => id !== String(trackId)),
      };
    },

    async togglePlaylistTrack(kind: number, track: Track) {
      const ids = this.membership[Number(kind)] || [];
      const at = ids.indexOf(String(track.id));
      if (at === -1) {
        return this.addToPlaylist(kind, track);
      }
      return this.removeFromPlaylist(kind, track, at);
    },

    async addToPlaylist(kind: number, track: Track, silent = false) {
      if (track.id.startsWith("local:")) {
        if (!silent) Notify.create({ message: "Локальный файл нельзя добавить в Яндекс Музыку" });
        return false;
      }
      try {
        await api.playlistAdd(kind, track.id, track.album_id || track.id, 0);
        const target = this.playlists.find((p) => p.kind === kind);
        if (target) target.track_count += 1;
        this.markInPlaylist(kind, track.id, true);
        if (!silent) Notify.create({ message: "Добавил в плейлист" });
        return true;
      } catch (e) {
        if (!silent) notifyError(e, "Не удалось добавить в плейлист");
        return false;
      }
    },

    async addTracksToPlaylist(kind: number, tracks: Track[]) {
      let added = 0;
      // Each single insert goes to the front of the playlist.
      for (const track of [...tracks].reverse()) {
        if (await this.addToPlaylist(kind, track, true)) added += 1;
      }
      const target = this.playlists.find((p) => p.kind === kind);
      Notify.create({
        type: added ? "positive" : "negative",
        message: added
          ? `Добавил ${added} из ${tracks.length} в «${target?.title ?? "плейлист"}»`
          : "Не удалось добавить треки",
      });
      return added;
    },

    async removeFromPlaylist(kind: number, track: Track, at: number) {
      try {
        await api.playlistRemove(
          kind,
          track.id,
          track.album_id || track.id,
          at,
        );
        const target = this.playlists.find((p) => p.kind === kind);
        if (target && target.track_count > 0) target.track_count -= 1;
        this.markInPlaylist(kind, track.id, false);
        Notify.create({ message: "Убрал из плейлиста" });
        return true;
      } catch (e) {
        this.membershipAt = 0;
        notifyError(e, "Не удалось убрать трек");
        return false;
      }
    },

    async moveInPlaylist(kind: number, before: string[], from: number, to: number) {
      if (this.pendingChanges.some(item => item.kind === kind)) {
        Notify.create({ message: "Сначала проверь предыдущее изменение плейлиста" });
        return false;
      }
      const title = this.playlists.find(item => item.kind === kind)?.title ?? String(kind);
      this.moving = true;
      this.rememberChange(kind, { type: "move", kind, title, before, from, to });
      try {
        await api.playlistMove(kind, before, from, to);
        this.membershipAt = 0;
        this.rememberChange(kind);
        return true;
      } catch (e) {
        notifyError(e, "Не удалось переместить трек");
        return false;
      } finally {
        this.moving = false;
      }
    },
  },
});
