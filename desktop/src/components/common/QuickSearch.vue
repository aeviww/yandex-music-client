<template>
  <q-dialog transition-show="fade" transition-hide="fade" :transition-duration="220" v-model="open" position="top" @show="input?.focus()" @hide="query = ''">
    <div class="mt-[10vh] w-[600px] max-w-[94vw] rounded-[var(--radius-panel)] border border-solid border-[color:var(--line)] bg-[var(--surface-2)] text-[var(--fg)] shadow-[var(--elev-1)]">
      <div class="border-0 border-solid flex items-center px-5 py-4 gap-3 border-b border-[var(--line)]">
        <Icon name="mingcute:search-2-line" />
        <input ref="input" v-model="query" autofocus aria-label="Быстрый поиск"
          placeholder="Треки, альбомы, артисты и разделы" class="min-w-0 flex-1 border-0 bg-transparent text-base !outline-none"
          @keydown.down.prevent="move(1)" @keydown.up.prevent="move(-1)"
          @keydown.enter.prevent="choose(rows[selected], $event.shiftKey)" />
        <button class="rounded-[var(--radius-control)] border-0 bg-[var(--hover)] px-2 py-1 text-xs" @click="open = false" aria-label="Закрыть">Esc</button>
      </div>
      <div class="p-2 max-h-[55vh] overflow-y-auto" ref="list">
        <button v-for="(row, i) in rows" :key="row.path || row.track?.id" type="button"
          class="flex items-center gap-3 w-full rounded-[var(--radius-item)] border-0 px-3 py-2.5 transition-colors text-left hover:bg-[var(--hover)]"
          :class="i === selected ? 'bg-[var(--hover)] text-[var(--accent)]' : ''"
          @click="choose(row, $event.shiftKey)">
          <Icon :name="row.track ? 'mingcute:music-line' : 'mingcute:arrow-right-line'" :size="17" />
          <span class="min-w-0 flex-1 truncate">{{ row.label }}</span>
          <span class="text-xs text-[var(--fg-faint)]">{{ row.group }}</span>
        </button>
        <div v-if="busy || failed || !rows.length" class="text-[var(--fg-dim)] p-3" role="status">
          {{ busy ? 'Ищу в каталоге…' : failed ? 'Каталог недоступен' : 'Совпадений нет' }}
        </div>
      </div>
      <div class="border-0 border-solid px-5 py-3 text-xs text-[var(--fg-dim)] border-t border-[var(--line)]">
        ↑ ↓ Выбрать · Enter Открыть или слушать · Shift + Enter Играть следующим
      </div>
    </div>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { useRouter } from "vue-router";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import { artistNames } from "@/lib/format";
import { matchTracks, normalize } from "@/lib/quickSearch";
import { readCache } from "@/lib/cache";
import { usePlayerStore } from "@/stores/player/index";
import { useLibraryStore } from "@/stores/library";
import { useLocalMusic } from "@/stores/localMusic";
import { useAuthStore } from "@/stores/auth";

type Row = { label: string; group: string; path?: string; track?: Track };
const player = usePlayerStore();
const library = useLibraryStore();
const auth = useAuthStore();
const local = useLocalMusic();
const router = useRouter();
const input = ref<HTMLInputElement>();
const list = ref<HTMLElement>();
const open = ref(false);
const query = ref("");
const selected = ref(0);
const busy = ref(false);
const failed = ref(false);
const remote = ref<Row[]>([]);
const liked = shallowRef<Track[]>([]);
const sections = [
  ["Поиск по строке песни", "/search?mode=lyrics"],
  ["Музыка на компьютере", "/local"], ["Моя волна", "/wave"], ["Мне нравится", "/liked"],
  ["Плейлисты", "/playlists"], ["Поиск по библиотеке", "/library"], ["Статистика", "/stats"],
  ["Настройки", "/settings"], ["Главная", "/"],
];
function show() {
  open.value = true;
  selected.value = 0;
  liked.value = readCache<Track[]>("liked.tracks") || [];
  void local.update();
}
defineExpose({ show });
function shortcut(e: KeyboardEvent) {
  if (!(e.ctrlKey || e.metaKey) || e.code !== "KeyK" || e.altKey || e.shiftKey) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  if (!e.repeat) show();
}
onMounted(() => window.addEventListener("keydown", shortcut, true));
onBeforeUnmount(() => window.removeEventListener("keydown", shortcut, true));

function song(track: Track, group: string): Row {
  return { track, group, label: [track.title, artistNames(track.artists)].filter(Boolean).join(" · ") };
}
const rows = computed(() => {
  if (!open.value) return [];
  const q = normalize(query.value.trim());
  const result: Row[] = sections.filter(([label]) => normalize(label).includes(q))
    .map(([label, path]) => ({ label, path, group: "Раздел" }));
  if (q) {
    for (const p of library.playlists.filter(p => normalize(p.title).includes(q)).slice(0, 4))
      result.push({ label: p.title, path: "/playlists/" + p.kind, group: "Плейлист" });
  }
  const sources: [Track[], string][] = [[player.queue, "Очередь"], [liked.value, "Мне нравится"], [local.tracks, "На диске"]];
  const seen = new Set<string>();
  for (const [tracks, group] of sources) {
    for (const t of matchTracks(tracks, q, q ? 5 : 2)) {
      if (!seen.has(t.id)) result.push(song(t, group));
      seen.add(t.id);
    }
  }
  result.push(...remote.value.filter(r => !r.track || !seen.has(r.track.id)));
  if (q.split(/\s+/).length >= 2 && query.value.trim().length <= 160) {
    result.push({
      label: "Искать по строке песни",
      group: "Genius · NetEase",
      path: router.resolve({ name: "search", query: { mode: "lyrics", q: query.value.trim() } }).fullPath,
    });
  }
  return result;
});
watch([query, open, () => auth.profile?.uid], ([value, shown, uid], _, cleanup) => {
  selected.value = 0;
  busy.value = failed.value = false;
  remote.value = [];
  if (!shown) liked.value = [];
  const q = value.trim();
  if (!shown || q.length < 2 || !uid) return;
  busy.value = true;
  let active = true;
  const timer = setTimeout(async () => {
    try {
      const data = await api.search(q);
      if (!active) return;
      remote.value = [
        ...data.tracks.slice(0, 8).map(t => song(t, "Яндекс Музыка")),
        ...data.artists.slice(0, 3).map(a => ({ label: a.name, path: "/artist/" + a.id, group: "Артист" })),
        ...data.albums.slice(0, 3).map(a => ({ label: a.title, path: "/album/" + a.id, group: "Альбом" })),
      ];
    } catch { if (active) failed.value = true; }
    finally { if (active) busy.value = false; }
  }, 250);
  cleanup(() => { active = false; clearTimeout(timer); });
});
function move(step: number) {
  const count = rows.value.length;
  if (!count) return;
  selected.value = (selected.value + step + count) % count;
  void nextTick(() => list.value?.children[selected.value]?.scrollIntoView({ block: "nearest" }));
}
function choose(row?: Row, next = false) {
  if (!row) return;
  open.value = false;
  if (row.path) void router.push(row.path);
  else if (row.track) {
    if (next) player.playNext(row.track);
    else void player.playQueue([row.track]);
  }
}
</script>
