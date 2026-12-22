<script setup lang="ts">
import { computed, ref } from "vue";
import { api } from "@/api/client";
import { formatDuration } from "@/lib/format";
import type { Clip, VideoSource } from "@/lib/clips";
import ClipVideo from "./ClipVideo.vue";

const props = defineProps<{
  clip: Clip;
  artist: string;
  source?: VideoSource;
  loading: boolean;
  message: string;
  lyrics: boolean;
}>();
const emit = defineEmits<{ failed: []; ready: []; lyrics: []; close: []; retry: [] }>();
const container = ref<HTMLElement>();
const media = ref<InstanceType<typeof ClipVideo>>();
const paused = ref(true);
const waiting = ref(true);
const duration = ref(0);
const position = ref(0);
const muted = ref(false);
const volume = ref(1);
const previousVolume = ref(1);
const elapsed = computed(() => formatDuration(position.value * 1000));

function update() {
  const video = media.value?.video;
  if (!video) return;
  paused.value = video.paused;
  position.value = video.currentTime;
  duration.value = Number.isFinite(video.duration) ? video.duration : 0;
}

function toggle() {
  const video = media.value?.video;
  if (!video) return;
  if (video.paused) void video.play().catch(() => { waiting.value = false; });
  else video.pause();
}

function seek(value: number) {
  const video = media.value?.video;
  if (video) video.currentTime = Math.max(0, Math.min(duration.value, value));
  update();
}

function setVolume(value: number) {
  const video = media.value?.video;
  if (!video) return;
  if (value > 0) previousVolume.value = value;
  volume.value = value;
  video.volume = value;
  muted.value = video.muted = value === 0;
}

function fullscreen() {
  if (document.fullscreenElement) void document.exitFullscreen();
  else void container.value?.requestFullscreen();
}

function onKey(event: KeyboardEvent) {
  if ((event.target as HTMLElement).closest("button,input,[role=slider]")) return;
  if (event.key === " ") toggle();
  else if (event.key === "ArrowLeft") seek(position.value - 5);
  else if (event.key === "ArrowRight") seek(position.value + 5);
  else return;
  event.preventDefault();
}

function external() {
  void api.openExternal("https://music.yandex.ru/clip/" + encodeURIComponent(props.clip.clipId));
}
</script>

<template>
  <div ref="container" class="viewer" tabindex="0" autofocus @keydown="onKey">
    <header>
      <div class="min-w-0 flex-1">
        <h2 class="m-0 truncate text-base font-semibold leading-snug">{{ clip.title }}</h2>
        <p class="m-0 truncate text-xs text-[color:var(--fg-dim)]">{{ artist }}{{ message ? " · " + message : "" }}</p>
      </div>
      <button v-if="lyrics" class="lyrics" @click="emit('lyrics')">
        <Icon name="ph:microphone-stage" :size="17" /> Текст
      </button>
      <button title="Открыть в Яндекс Музыке" aria-label="Открыть в Яндекс Музыке" @click="external">
        <Icon name="ph:arrow-square-out" :size="19" />
      </button>
      <button aria-label="Закрыть" @click="emit('close')"><Icon name="ph:x" :size="19" /></button>
    </header>

    <div class="screen">
      <ClipVideo v-if="source" ref="media" :key="source.url" :source="source"
        class="h-full w-full object-contain" @failed="emit('failed')" @ready="emit('ready')"
        @timeupdate="update" @loadedmetadata="update" @pause="update" @play="update"
        @waiting="waiting = true" @canplay="waiting = false" @click="toggle" />
      <q-spinner v-if="loading || (source && waiting)" class="overlay" size="32px" color="primary" />
      <button v-else-if="!source" class="retry" @click="emit('retry')">Попробовать снова</button>
      <button v-else-if="paused" class="overlay resume" aria-label="Продолжить" @click="toggle">
        <Icon name="ph:play-fill" :size="24" />
      </button>
    </div>

    <footer v-if="source">
      <button :aria-label="paused ? 'Воспроизвести' : 'Пауза'" @click="toggle">
        <Icon :name="paused ? 'ph:play-fill' : 'ph:pause-fill'" :size="20" />
      </button>
      <span>{{ elapsed }}</span>
      <q-slider class="min-w-0 flex-1" :model-value="position" :min="0" :max="duration || 1" :step="0.1"
        aria-label="Позиция клипа" dense color="primary" thumb-size="17px" track-size="4px"
        @update:model-value="seek($event ?? 0)" />
      <span>{{ formatDuration(duration * 1000) }}</span>
      <button :aria-label="muted ? 'Включить звук' : 'Выключить звук'"
        @click="setVolume(muted ? previousVolume : 0)">
        <Icon :name="muted ? 'ph:speaker-slash' : 'ph:speaker-high'" :size="18" />
      </button>
      <q-slider class="volume" :model-value="volume" :min="0" :max="1" :step="0.01" dense
        aria-label="Громкость" color="primary" thumb-size="15px" track-size="4px"
        @update:model-value="setVolume($event ?? 0)" />
      <button aria-label="Полный экран" @click="fullscreen"><Icon name="ph:corners-out" :size="18" /></button>
    </footer>
  </div>
</template>

<style scoped>
.viewer {
  width: min(960px, 94vw, calc((92dvh - 124px) * 16 / 9));
  max-width: 94vw;
  overflow: hidden;
  border-radius: var(--radius-panel);
  background: var(--bg);
  color: var(--fg);
}
.viewer:fullscreen { display: flex; flex-direction: column; width: 100%; max-width: none; border-radius: 0; }
.viewer:fullscreen .screen { flex: 1; min-height: 0; aspect-ratio: auto; }
header, footer { display: flex; align-items: center; gap: 12px; padding: 12px 16px; }
footer :deep(.q-slider__track) { background: color-mix(in srgb, var(--fg) 18%, transparent); }
footer :deep(.q-slider__inner) { background: transparent; }
footer :deep(.q-slider__selection), footer :deep(.q-slider__thumb) { color: var(--accent); }
footer span { min-width: 3.2em; text-align: center; }
header { padding-left: 20px; }
footer { font-size: 12px; color: var(--fg-dim); font-variant-numeric: tabular-nums; }
button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 34px;
  height: 34px;
  border: 0;
  border-radius: var(--radius-control);
  background: transparent;
  color: var(--fg);
  cursor: pointer;
}
button:hover { background: var(--hover); }
.lyrics, .retry { padding: 0 12px; gap: 6px; font-size: 13px; color: var(--accent); background: var(--hover); }
.screen { position: relative; display: grid; place-items: center; aspect-ratio: 16 / 9; background: #000; }
.screen video { position: absolute; inset: 0; cursor: pointer; }
.overlay { position: absolute; }
.resume { height: 54px; width: 54px; border-radius: 50%; color: var(--on-accent); background: var(--accent); }
.volume { flex: 0 0 76px; width: 76px; }
@media (max-width: 640px) {
  header, footer { padding: 10px; gap: 4px; }
  .volume { display: none; }
  footer span { min-width: 2.6em; }
}
</style>
