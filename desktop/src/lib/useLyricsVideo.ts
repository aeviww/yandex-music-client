import { computed, ref, watch } from "vue";
import { usePlayerStore } from "@/stores/player";
import { api } from "@/api/client";
import { animatedArtwork } from "./motion";
import { clipStream, lyricsClip, normalizeClips, type VideoSource } from "./clips";

export function useLyricsVideo() {
  const player = usePlayerStore();
  const busy = ref(false);
  const message = ref("");
  const broken = ref("");
  const enabled = ref(false);
  const source = computed(() => enabled.value && lyricsClip.value?.track === player.current?.id
    ? lyricsClip.value?.source : undefined);
  const artwork = computed(() => {
    const uri = player.current?.video_url;
    if (!animatedArtwork.value || !uri || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return "";
    const url = "https://" + uri.replace(/^(https?:)?\/\//, "");
    return url === broken.value ? "" : url;
  });

  watch(() => player.current?.id, id => {
    enabled.value = !!id && lyricsClip.value?.track === id;
    if (!enabled.value) lyricsClip.value = undefined;
    busy.value = false;
    message.value = "";
  }, { immediate: true });

  function failed() {
    enabled.value = false;
    lyricsClip.value = undefined;
    message.value = "Клип недоступен";
  }

  async function toggle() {
    const id = player.current?.id;
    if (!id || busy.value) return;
    if (lyricsClip.value?.track === id) {
      enabled.value = !enabled.value;
      return;
    }
    busy.value = true;
    message.value = "";
    try {
      const clips = normalizeClips(await api.section("trackClips", id));
      const clip = clips.find(item => item.playerId);
      if (!clip) throw new Error("Нет клипа");
      const video: VideoSource = await clipStream(clip);
      if (player.current?.id !== id) return;
      lyricsClip.value = { track: id, source: video };
      enabled.value = true;
    } catch {
      if (player.current?.id === id) failed();
    } finally {
      if (player.current?.id === id) busy.value = false;
    }
  }
  return { artwork, broken, source, busy, message, failed, toggle };
}
