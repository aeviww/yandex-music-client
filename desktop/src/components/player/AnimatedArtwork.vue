<script setup lang="ts">
import { usePlayerStore } from "@/stores/player";
import { useLyricsVideo } from "@/lib/useLyricsVideo";
import ClipVideo from "./ClipVideo.vue";

defineProps<{ cover: string; lyrics?: boolean }>();
const player = usePlayerStore();
const { video, source, moving, broken, failed, disableClip } = useLyricsVideo();
defineExpose({ source, disableClip });
</script>

<template>
  <div class="artwork" aria-hidden="true" :class="{ lyrics }">
    <ClipVideo v-if="source" :key="source.url" :source="source" :time="player.progress"
      :playing="player.isPlaying" @failed="failed" />
    <video v-else-if="video && player.isPlaying" :key="video" :src="video" :poster="cover"
      autoplay muted loop playsinline @error="broken = true" />
    <img v-else-if="cover" :src="cover" :class="{ moving: moving && player.isPlaying }" alt="" decoding="async" />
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
