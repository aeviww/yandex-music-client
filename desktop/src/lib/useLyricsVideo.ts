import { computed, ref, shallowRef, watch } from "vue";
import { usePlayerStore } from "@/stores/player";
import { api } from "@/api/client";
import { animatedArtwork } from "./motion";
import { clipStream, lyricsClip, normalizeClips, type VideoSource } from "./clips";

const dismissed = ref<string>();

export function useLyricsVideo() {
  const player = usePlayerStore();
  const source = shallowRef<VideoSource>();
  const video = ref("");
  const broken = ref(false);
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  const moving = computed(() => animatedArtwork.value && !reduced.matches);

  function disableClip() {
    dismissed.value = player.current?.id;
    lyricsClip.value = undefined;
    source.value = undefined;
  }

  function failed() {
    console.warn("Не удалось воспроизвести фоновый клип", player.current?.id);
    disableClip();
  }

  watch(() => player.current?.id, id => {
    broken.value = false;
    if (dismissed.value !== id) dismissed.value = undefined;
    if (lyricsClip.value?.track !== id) lyricsClip.value = undefined;
  }, { immediate: true });

  watch([() => player.current?.id, moving, broken, lyricsClip], async ([id, enabled, skipCover, selected], _, cleanup) => {
    let active = true;
    cleanup(() => { active = false; });
    source.value = undefined;
    video.value = "";
    if (!id) return;
    if (selected?.track === id) {
      source.value = selected.source;
      return;
    }
    if (!enabled || !/^\d+$/.test(id)) return;
    try {
      const current = player.current?.video_url;
      const result = current && !skipCover
        ? { video: current }
        : await api.section<{ video?: string }>(skipCover ? "trackClips" : "trackBackground", id);
      if (!active) return;
      if (result?.video) {
        video.value = "https://" + result.video.replace(/^(https?:)?\/\//, "");
        return;
      }
      if (dismissed.value === id) return;
      const clip = normalizeClips(result).find(item => item.playerId);
      if (!clip) return;
      const stream = await clipStream(clip);
      if (active && dismissed.value !== id) source.value = stream;
    } catch (error) {
      if (active) console.warn("Не удалось загрузить фон трека", id, error);
    }
  }, { immediate: true });

  return { video, source, moving, broken, failed, disableClip };
}
