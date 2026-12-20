<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { usePlayerStore } from "@/stores/player";
import { animatedArtwork } from "@/lib/motion";
import { api } from "@/api/client";

defineProps<{ cover: string }>();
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
  <div class="artwork">
    <video v-if="video" :key="video" :src="video" :poster="cover" autoplay muted loop playsinline @error="failed = true" />
    <img v-else :src="cover" :class="{ moving: playing }" alt="" decoding="async" />
  </div>
</template>

<style scoped>
.artwork { width: 100%; height: 100%; overflow: hidden; border-radius: inherit; }
.artwork > * { display: block; width: 100%; height: 100%; object-fit: cover; }
@media (prefers-reduced-motion: no-preference) {
  .moving { animation: artwork-pan 18s ease-in-out infinite alternate; }
  @keyframes artwork-pan {
    from { transform: scale(1.01); }
    to { transform: scale(1.09) translate(-1%, 1%); }
  }
}
</style>
