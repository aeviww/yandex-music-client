<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { usePlayerStore } from "@/stores/player";
import { animatedArtwork } from "@/lib/motion";
import { api } from "@/api/client";

defineProps<{ cover: string; lyrics?: boolean }>();
const player = usePlayerStore();
const extra = ref("");
const failed = ref(false);
const playing = computed(() => animatedArtwork.value && player.isPlaying);
const video = computed(() => {
  const uri = player.current?.video_url || extra.value;
  if (!uri || failed.value || !playing.value || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return "";
  return "https://" + uri.replace(/^(https?:)?\/\//, "");
});

watch(() => animatedArtwork.value && player.current?.id, async (id, _, cleanup) => {
  extra.value = "";
  failed.value = false;
  if (!id || player.current?.video_url || !/^\d+$/.test(id)) return;
  let active = true;
  cleanup(() => { active = false; });
  try {
    const track = await api.track(id);
    if (active) extra.value = track.video_url || "";
  } catch {
    // Оставляем обложку из очереди при недоступности каталога.
  }
}, { immediate: true });
</script>

<template>
  <div class="artwork" aria-hidden="true" :class="{ lyrics }">
    <video v-if="video" :key="video" :src="video" :poster="cover" autoplay muted loop playsinline @error="failed = true" />
    <img v-else-if="cover" :src="cover" :class="{ moving: playing }" alt="" decoding="async" />
  </div>
</template>

<style scoped>
.artwork {
  position: absolute;
  inset: 0;
  z-index: -3;
  overflow: hidden;
  pointer-events: none;
  --blur: 54px;
  --opacity: .65;
}
.lyrics {
  --blur: var(--lyrics-bg-blur);
  --opacity: var(--lyrics-bg-opacity);
}
.artwork > * { display: block; width: 100%; height: 100%; object-fit: cover; }
video { opacity: .8; }
img {
  opacity: var(--opacity);
  filter: blur(var(--blur)) saturate(1.45);
  transform: scale(1.25);
}
@media (prefers-reduced-motion: no-preference) {
  .moving { animation: artwork-pan 17s ease-in-out infinite alternate; }
  @keyframes artwork-pan {
    from { transform: scale(1.32) translate(-7%, -4%); }
    to { transform: scale(1.55) translate(8%, 5%); }
  }
}
</style>
