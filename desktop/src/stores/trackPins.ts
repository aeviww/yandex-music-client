import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { syncPins } from "@/lib/syncSettings";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import { useAuthStore } from "@/stores/auth";

export const useTrackPins = defineStore("trackPins", () => {
  const auth = useAuthStore();
  const tracks = ref<Track[]>([]);
  const busy = ref(false);
  const error = ref(false);
  let generation = 0;

  function pinned(id: string) {
    return tracks.value.some(track => track.id === id);
  }

  async function refresh(track?: Track) {
    const uid = auth.profile?.uid;
    if (!uid || busy.value) return;
    const version = generation;
    busy.value = true;
    error.value = false;
    try {
      if (!syncPins.value) {
        const key = "pinnedTracks:" + uid;
        if (!track) {
          tracks.value = JSON.parse(localStorage.getItem(key) || "[]");
          return;
        }
        const next = pinned(track.id)
          ? tracks.value.filter(item => item.id !== track.id) : [track, ...tracks.value];
        localStorage.setItem(key, JSON.stringify(next));
        tracks.value = next;
        return;
      }
      const result = await api.pinnedTracks(uid, track
        ? [track.id, track.album_id ?? "", !pinned(track.id)] : undefined);
      if (version === generation) tracks.value = result;
    } catch {
      if (version === generation) error.value = true;
    } finally {
      if (version === generation) busy.value = false;
    }
  }

  watch([() => auth.profile?.uid, syncPins], () => {
    generation++;
    tracks.value = [];
    busy.value = false;
    error.value = false;
    void refresh();
  }, { immediate: true });

  return { tracks, busy, error, pinned, refresh };
});
