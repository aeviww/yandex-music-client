<script setup lang="ts">
import { formatDuration } from "@/lib/format";
import { computed, ref, watch } from "vue";
import { api } from "@/api/client";
import { usePlayerStore } from "@/stores/player";
import { clipStream, lyricsClip, normalizeClips, type Clip, type VideoSource } from "@/lib/clips";
import ClipViewer from "@/components/player/ClipViewer.vue";

const props = defineProps<{ id: string; artist: string; initial?: Clip[] }>();
const player = usePlayerStore();
const clips = ref<Clip[]>([]);
const selected = ref<Clip>();
const source = ref<VideoSource>();
const loading = ref(false);
const message = ref("");
const preview = ref(false);
const trackId = computed(() => String(selected.value?.trackIds?.[0] ?? ""));

const rail = ref<HTMLDivElement>();
const canBack = ref(false);
const canNext = ref(false);

function updateRail() {
  const el = rail.value;
  canBack.value = !!el && el.scrollLeft > 1;
  canNext.value = !!el && el.scrollLeft + el.clientWidth < el.scrollWidth - 1;
}

function scroll(direction: number) {
  const el = rail.value;
  if (!el) return;
  el.scrollBy({ left: direction * el.clientWidth, behavior: "smooth" });
}

watch(rail, (el, _, cleanup) => {
  if (!el) return;
  const observer = new ResizeObserver(updateRail);
  observer.observe(el);
  cleanup(() => observer.disconnect());
});
watch(clips, updateRail, { flush: "post" });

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

function poster(clip: Clip) {
  const uri = clip.cover?.uri || clip.thumbnail;
  if (typeof uri !== "string") return;
  return "https://" + uri.replace(/^(https?:)?\/\//, "").replace("%%", "400x400");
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
  <section class="mt-8 min-w-0">
    <div class="mb-3 flex items-center gap-2">
      <h2 class="m-0 text-[length:var(--section-title)] font-semibold leading-tight">Клипы</h2>
      <span v-if="clips.length" class="text-xs text-[color:var(--fg-dim)]">{{ clips.length }}</span>
      <div v-if="canBack || canNext" class="ml-auto flex gap-1">
        <button class="arrow" :disabled="!canBack" aria-label="Предыдущие клипы" @click="scroll(-1)">
          <Icon name="ph:caret-left" :size="16" />
        </button>
        <button class="arrow" :disabled="!canNext" aria-label="Следующие клипы" @click="scroll(1)">
          <Icon name="ph:caret-right" :size="16" />
        </button>
      </div>
    </div>
    <div v-if="clips.length" ref="rail" class="clip-rail" @scroll.passive="updateRail">
      <button v-for="clip in clips" :key="clip.clipId" class="clip" :title="clip.title" @click="play(clip)">
        <span class="poster">
          <img v-if="poster(clip)" :src="poster(clip)" loading="lazy" alt="" />
          <span class="play"><Icon name="ph:play-fill" :size="17" /></span>
          <span v-if="clip.duration" class="runtime">{{ formatDuration(clip.duration * 1000) }}</span>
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
      <ClipViewer v-if="selected" :clip="selected" :artist="artist" :source="source"
        :loading="loading" :message="message" :lyrics="!!trackId && !!source && !preview"
        @ready="player.isPlaying && player.toggle()" @failed="unavailable" @lyrics="showLyrics"
        @close="selected = undefined" @retry="play(selected)" />
    </q-dialog>
  </section>
</template>

<style scoped>
.clip-rail {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: clamp(190px, 28%, 320px);
  gap: var(--space);
  overflow-x: auto;
  scroll-snap-type: x mandatory;
  scrollbar-width: none;
  padding: 2px 0 6px;
}
.clip, .arrow { border: 0; padding: 0; color: inherit; background: transparent; cursor: pointer; }
.arrow { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 50%; }
.arrow:hover { background: var(--hover); }
.arrow:disabled { opacity: .35; cursor: default; }
.clip { min-width: 0; text-align: left; scroll-snap-align: start; }
.clip:hover, .clip:focus-visible { color: var(--accent); }
.poster {
  display: block;
  position: relative;
  overflow: hidden;
  aspect-ratio: 16/9;
  border-radius: var(--radius-card);
  background: var(--surface-2);
}
.poster img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; transition: transform 250ms ease-out; }
.clip:hover img { transform: scale(1.04); }
.play, .runtime { position: absolute; background: rgb(0 0 0 / 68%); color: white; }
.play { display: grid; place-items: center; inset: auto auto 10px 10px; width: 32px; height: 32px; border-radius: 50%; }
.clip:is(:hover, :focus-visible) .play { background: var(--accent); color: var(--on-accent); }
.runtime { right: 10px; bottom: 10px; border-radius: 5px; padding: 2px 6px; font: 500 11px/1.45 var(--app-font); font-variant-numeric: tabular-nums; }
</style>
