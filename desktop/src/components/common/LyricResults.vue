<template>
  <section class="mt-6" aria-live="polite">
    <p v-if="!query" class="text-[var(--fg-dim)] text-sm">
      Введи несколько слов подряд и нажми Enter. Для поиска отправим строку в Genius и NetEase.
    </p>
    <p v-else-if="!validLine(query)" role="alert">Введи хотя бы два слова, до 160 символов.</p>
    <div v-else-if="loading" class="flex items-center gap-2">
      <q-spinner size="18px" color="primary" /> Ищу совпадения в текстах…
    </div>
    <div v-else-if="failed" class="flex flex-wrap items-center gap-3" role="alert">
      Не удалось загрузить тексты.
      <button type="button" class="action-button" @click="load"><Icon name="ph:arrows-clockwise" :size="16" />Повторить поиск</button>
    </div>
    <div v-else-if="!rows.length" class="flex flex-wrap items-center gap-3">
      Совпадений нет. Попробуй другую строку или более короткую фразу.
      <button type="button" class="action-button" @click="load"><Icon name="ph:arrows-clockwise" :size="16" />Повторить поиск</button>
    </div>
    <template v-else>
      <h2 class="m-0 mb-3 text-xl tracking-tight font-semibold">Совпадения в текстах</h2>
      <article v-for="(row, i) in rows" :key="i" class="border-0 border-solid py-4 border-b border-[var(--line)]">
        <TrackRow v-if="row.track" :track="row.track" :index="i" :show-index="false"
          @play="play(row.track)" />
        <div v-else class="flex items-center gap-3 px-3 py-1">
          <div class="flex-1 min-w-0">
            <div class="font-medium truncate">{{ row.title }}</div>
            <div class="text-xs text-[var(--fg-dim)] truncate">{{ row.artist }}</div>
          </div>
          <q-spinner v-if="row.status === 'loading'" size="16px" aria-label="Ищу запись" />
          <button v-else type="button" class="action-button" @click="emit('catalog', row.artist + ' ' + row.title)">
            {{ row.status === 'error' ? 'Повторить в каталоге' : 'Найти в Яндекс Музыке' }}
          </button>
        </div>
        <div class="flex items-baseline gap-4 mt-2 px-3 text-sm text-[var(--fg-dim)]">
          <p class="m-0 flex-1 break-words">«{{ row.excerpt.before }}<mark class="bg-transparent text-[color:var(--accent)] font-medium">{{ row.excerpt.match }}</mark>{{ row.excerpt.after }}»</p>
          <span class="text-xs text-[var(--fg-faint)]">{{ row.source }}</span>
        </div>
      </article>
    </template>
  </section>
</template>

<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from "vue";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import { highlightLine, resolveLines, validLine, type LineResult } from "@/lib/lyricSearch";
import { usePlayerStore } from "@/stores/player/index";
import { sourceOrder } from "@/lib/lyricsSource";
import TrackRow from "./TrackRow.vue";

const props = defineProps<{ query: string }>();
const emit = defineEmits<{ catalog: [query: string] }>();
const rows = ref<(LineResult & { excerpt: ReturnType<typeof highlightLine> })[]>([]);
const loading = ref(false);
const failed = ref(false);
const player = usePlayerStore();
let request = 0;

async function load() {
  const id = ++request;
  const current = () => id === request;
  rows.value = [];
  failed.value = false;
  loading.value = validLine(props.query);
  if (!loading.value) return;
  try {
    const hits = await api.searchLine(props.query,sourceOrder("auto"));
    if (!current()) return;
    rows.value = hits.map(hit => ({
      ...hit,
      excerpt: highlightLine(hit.fragment, props.query),
      track: null,
      status: "loading",
    }));
    loading.value = false;
    await resolveLines(rows.value, api.search, current);
  } catch {
    if (current()) failed.value = true;
  } finally {
    if (current()) loading.value = false;
  }
}

function play(track: Track) {
  const tracks = rows.value.flatMap(row => row.track ? [row.track] : []);
  void player.playQueue(tracks, tracks.findIndex(t => t.id === track.id));
}
watch(() => props.query, load, { immediate: true });
onBeforeUnmount(() => { request++; });
</script>
