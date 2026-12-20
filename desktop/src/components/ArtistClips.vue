<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { api } from "@/api/client";
import { usePlayerStore } from "@/stores/player";
import { clipStream, lyricsClip, normalizeClips, type Clip, type VideoSource } from "@/lib/clips";
import ClipVideo from "@/components/player/ClipVideo.vue";

const props = defineProps<{ id: string; initial?: Clip[] }>();
const player = usePlayerStore();
const clips = ref<Clip[]>([]);
const selected = ref<Clip>();
const source = ref<VideoSource>();
const loading = ref(false);
const message = ref("");
const preview = ref(false);
const trackId = computed(() => String(selected.value?.trackIds?.[0] ?? ""));

const pending = ref(false);
const loadError = ref(false);
const revision = ref(0);
watch(() => [props.id, props.initial, revision.value] as const, async ([id, initial], _, cleanup) => {
  let active = true;
  cleanup(() => { active = false; });
  clips.value = normalizeClips(initial);
  pending.value = true;
  loadError.value = false;
  try {
    const rows = await api.section("clips", id);
    if (active) clips.value = normalizeClips([...normalizeClips(rows), ...clips.value]);
  } catch {
    if (active) loadError.value = true;
  } finally {
    if (active) pending.value = false;
  }
}, { immediate: true });

function posterfunction poster(clip: Clip) {
  const uri = clip.cover?.uri || clip.thumbnail;
  if (typeof uri !== "string") return;
  return "https://" + uri.replace(/^(https?:)?\/\//, "").replace("%%", "640x360");
}

function unavailable() {
  const url = selected.value?.previewUrl;
  if (!preview.value && url?.startsWith("https://")) {
    preview.value = true;
    source.value = { url, format: "MP4" };
    message.value = "Доступно только превью";
  } else {
    source.value = undefined;
    message.value = "Не удалось воспроизвести клип";
  }
}

async function play(clip: Clip) {
  selected.value = clip;
  source.value = undefined;
  loading.value = true;
  preview.value = false;
  message.value = "";
  try {
    if (!clip.playerId) {
      const details = await api.section("clipDetails", String(clip.clipId));
      if (selected.value?.clipId !== clip.clipId) return;
      const match = normalizeClips(details).find(item => String(item.clipId) === String(clip.clipId));
      if (match) Object.assign(clip, match, { clipId: clip.clipId });
    }
    const stream = await clipStream(clip);
    if (selected.value?.clipId === clip.clipId) source.value = stream;
  } catch {
    if (selected.value?.clipId === clip.clipId) unavailable();
  } finally {
    if (selected.value?.clipId === clip.clipId) loading.value = false;
  }
}

async function showLyrics() {
  if (!source.value || !trackId.value) return;
  const id = trackId.value;
  const video = source.value;
  try {
    const track = await api.track(id);
    if (id !== trackId.value) return;
    selected.value = undefined;
    lyricsClip.value = { track: id, source: video };
    await player.playQueue([track], 0);
    await player.openLyricsFullscreen();
  } catch {
    message.value = "Текст недоступен";
  }
}
</script>

<template>
  <section class="my-6 min-w-0">
    <h2 class="mb-3 text-[length:var(--section-title)] font-semibold leading-tight">Клипы</h2>
    <div v-if="clips.length" class="clip-rail">
      <button v-for="clip in clips" :key="clip.clipId" class="min-w-0 border-0 bg-transparent p-0 text-left" @click="play(clip)">
        <span class="poster">
          <img v-if="poster(clip)" :src="poster(clip)" loading="lazy" alt="" />
          <Icon name="ph:play-fill" :size="22" class="absolute bottom-3 left-3 text-white drop-shadow" />
        </span>
        <span class="mt-2 block truncate text-[13px] font-medium">{{ clip.title }}</span>
      </button>
    </div>
    <q-spinner v-else-if="pending" />
    <button v-else-if="loadError" class="text-sm text-[color:var(--accent)]" @click="revision++">
      Не удалось загрузить клипы. Повторить
    </button>
    <p v-else class="text-sm text-[color:var(--fg-dim)]">У артиста пока нет доступных клипов</p>
    <q-dialog :model-value="!!selected" @hide="selected = undefined">
      <div v-if="selected" class="w-[900px] !max-w-[90vw] rounded-xl bg-[var(--surface-2)] p-4">
        <q-spinner v-if="loading" />
        <ClipVideo v-else-if="source" :key="source.url" class="max-h-[70vh] w-full" :source="source"
          @ready="player.isPlaying && player.toggle()" @failed="unavailable" />
        <div class="mt-3 flex items-center gap-4">
          <span class="min-w-0 flex-1 truncate">{{ selected.title }} {{ message }}</span>
          <button v-if="trackId && source && !preview" class="text-[color:var(--accent)]" @click="showLyrics">Текст</button>
          <button @click="api.openExternal('https://music.yandex.ru/clip/' + encodeURIComponent(selected.clipId))">
            Яндекс Музыка
          </button>
          <button v-close-popup aria-label="Закрыть"><Icon name="ph:x" :size="18" /></button>
        </div>
      </div>
    </q-dialog>
  </section>
</template>

<style scoped>
.clip-rail { display: grid; grid-auto-flow: column; grid-auto-columns: min(224px, 78%); gap: 16px; overflow-x: auto; padding-bottom: 8px; }
.poster { display: block; position: relative; overflow: hidden; aspect-ratio: 16/9; border-radius: var(--radius-card); background: var(--surface); }
.poster img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
</style>
