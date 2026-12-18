import { defineStore } from "pinia";
import { api } from "@/api/client";
import type { Track } from "@/api/types";

export const useLocalMusic = defineStore("localMusic", {
  state: () => ({
    folders: [] as string[],
    tracks: [] as Track[],
    busy: false,
    ready: false,
    message: "",
  }),
  actions: {
    async update(action: "read" | "add" | "remove" | "scan" = "read", path?: string) {
      if (this.busy || (action === "read" && this.ready)) return;
      this.busy = true;
      this.message = "";
      try {
        const result = await api.localLibrary(action, path);
        this.folders = result.folders;
        this.tracks = result.tracks.map(t => ({ ...t, cover_url: null, album_id: null }));
        this.ready = true;
        if (result.skipped) this.message = "Не удалось открыть файлов и папок: " + result.skipped;
      } catch (e) {
        this.message = e instanceof Error ? e.message : "Не удалось прочитать папки";
      } finally {
        this.busy = false;
      }
    },
  },
});
