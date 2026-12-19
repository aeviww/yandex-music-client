<template>
  <q-page class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !p-0 !overflow-hidden">
    <q-scroll-area class="flex-auto min-h-0">
      <div class="pt-[var(--page-top-gap)] px-[var(--page-padding,40px)] pb-[46px]">
        <header class="mb-4 flex flex-wrap items-center justify-between gap-4">
          <h1 class="m-0 text-[length:var(--page-title)] font-semibold leading-tight tracking-[-0.045em]">Поиск</h1>
          <div class="flex items-center gap-1" role="group" aria-label="Где искать">
            <button v-for="mode in modes" :key="mode.label" type="button"
              :aria-pressed="byLine === mode.line"
              class="rounded-[var(--radius-control)] border-0 px-3 py-1.5 text-[calc(12px*var(--text-scale,1))] font-medium text-[color:var(--fg-dim)] transition-colors duration-200 hover:text-[color:var(--fg)] aria-pressed:bg-[var(--surface-2)] aria-pressed:text-[color:var(--fg)]"
              @click="switchMode(mode.line)">{{ mode.label }}</button>
          </div>
        </header>
        <div class="relative w-full">
          <div class="group flex h-10 items-center gap-2.5 rounded-[var(--radius)] border border-solid border-[color:var(--line)] bg-[var(--surface)] px-4 transition-colors duration-200 focus-within:border-[color:var(--accent)]">
            <Icon name="ph:magnifying-glass" :size="17" class="shrink-0 text-[color:var(--fg-dim)] transition-colors group-focus-within:text-[color:var(--accent)]" />
            <input
              v-model="text"
              class="h-full min-w-0 flex-1 border-0 bg-transparent text-[calc(13px*var(--text-scale,1))] text-[color:var(--fg)] !outline-none placeholder:text-[color:var(--fg-faint)]"
              aria-label="Поиск музыки"
              type="text"
              spellcheck="false"
              ref="searchInput"
              :placeholder="byLine ? 'Вспомни несколько слов из песни' : 'Треки, артисты, альбомы'"
              :maxlength="byLine ? 160 : undefined"
              @input="suggestOpen = true"
              @keyup.enter="submit"
              @keydown.esc="closeSuggest"
              @focus="openSuggest"
              @blur="closeSuggestSoon"
            />
            <button v-if="text.trim()" type="button" class="border-0 bg-transparent cursor-pointer rounded-md px-2 py-1 text-[var(--accent)] text-xs hover:bg-[var(--hover)] focus-visible:outline focus-visible:outline-2 focus-visible:outline-[var(--accent)]" @click="submit">Найти</button>
            <button
              v-if="text"
              class="flex w-[22px] h-[22px] flex-none items-center justify-center rounded-[calc(var(--radius)*0.5)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none"
              type="button"
              title="Очистить"
              @click="clearQuery"
            >
              <Icon name="ph:x" :size="13" />
            </button>
          </div>

          <Transition enter-active-class="transition duration-200 ease-out" leave-active-class="transition duration-150 ease-in" enter-from-class="-translate-y-1 opacity-0" leave-to-class="-translate-y-1 opacity-0">
            <div
              v-if="!byLine && suggestOpen && suggestions.length"
              class="absolute z-[20] top-[calc(100%_+_6px)] right-0 left-0 overflow-hidden p-[6px] border border-solid border-[color:var(--line)] rounded-[var(--radius)] bg-[var(--surface-2)] shadow-[var(--elev-1)]"
            >
              <button
                v-for="hint in suggestions"
                :key="hint"
                class="flex w-full items-center px-[10px] py-[8px] border-0 rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] gap-[9px] text-left font-[inherit] transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                type="button"
                @mousedown.prevent @click="pick(hint)"
              >
                <Icon name="ph:magnifying-glass" :size="14" class="text-[color:var(--fg-faint)]" />
                <span class="truncate">{{ hint }}</span>
              </button>
            </div>
          </Transition>
        </div>

        <section v-if="!byLine && !result && !loading && !searchFailed" class="mt-6">
          <div v-if="recent.length" class="mb-6">
            <div class="mb-3 flex items-center justify-between">
              <h2 class="m-0 text-[length:var(--section-title)] leading-tight font-semibold tracking-tight">Недавние запросы</h2>
              <button type="button" class="border-0 text-xs text-[color:var(--fg-dim)] transition-colors hover:text-[color:var(--fg)]" @click="updateRecent([])">Очистить</button>
            </div>
            <div class="flex flex-wrap gap-2">
              <div v-for="term in recent" :key="term" class="flex max-w-full items-center rounded-full bg-[var(--surface)] transition-colors hover:bg-[var(--surface-2)]">
                <button class="flex min-w-0 items-center gap-2 border-0 py-2 pl-3 pr-1 text-[calc(12px*var(--text-scale,1))]" @click="pick(term)">
                  <Icon name="ph:clock-counter-clockwise" :size="14" class="shrink-0 text-[color:var(--fg-dim)]" />
                  <span class="truncate">{{ term }}</span>
                </button>
                <button class="grid size-8 shrink-0 place-items-center border-0 text-[color:var(--fg-faint)] hover:text-[color:var(--fg)]" :aria-label="'Удалить запрос ' + term" @click="updateRecent(recent.filter(value => value !== term))">
                  <Icon name="ph:x" :size="13" />
                </button>
              </div>
            </div>
          </div>
          <div class="grid grid-cols-[minmax(0,1.25fr)_minmax(220px,1fr)] gap-x-[calc(2*var(--space))] gap-y-8 max-[1100px]:grid-cols-1">
            <section>
              <div class="mb-3 flex items-center justify-between">
                <h2 class="m-0 text-[length:var(--section-title)] leading-tight font-semibold tracking-tight">{{ discoveries.length ? 'Недавно слушали' : 'Из коллекции' }}</h2>
                <router-link :to="discoveries.length ? '/stats?view=history' : '/playlists'" class="text-xs text-[color:var(--fg-dim)] hover:text-[color:var(--accent)]">Все →</router-link>
              </div>
              <button v-for="entry in suggestionsFromMusic" :key="entry.key"
                class="group flex w-full items-center gap-3 rounded-[var(--radius-item)] border-0 p-2 text-left transition-colors duration-200 hover:bg-[var(--surface)]"
                @click="entry.path ? router.push(entry.path) : pick(entry.title)">
                <span class="grid size-10 shrink-0 place-items-center overflow-hidden rounded-[var(--art-radius)] bg-[var(--surface-2)]">
                  <img v-if="entry.cover" :src="entry.cover" alt="" class="size-full object-cover transition-transform duration-300 group-hover:scale-105" />
                  <Icon v-else name="ph:music-note" :size="18" />
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-[calc(13px*var(--text-scale,1))] font-medium">{{ entry.title }}</span>
                  <span class="mt-1 block truncate text-xs text-[color:var(--fg-dim)]">{{ entry.subtitle }}</span>
                </span>
                <span class="text-[color:var(--fg-faint)] transition-transform duration-200 group-hover:translate-x-1 group-hover:text-[color:var(--accent)]">↗</span>
              </button>
            </section>
            <section>
              <h2 class="m-0 mb-3 text-[length:var(--section-title)] leading-tight font-semibold tracking-tight">По жанрам</h2>
              <div class="grid grid-cols-2 gap-x-5">
                <button v-for="genre in genres" :key="genre" class="group flex h-[44px] items-center justify-between gap-2 border-0 border-b border-solid border-[color:var(--line)] px-0 text-left text-[calc(13px*var(--text-scale,1))] font-medium transition-colors duration-200 hover:text-[color:var(--accent)]" @click="pick(genre)">
                  {{ genre }} <span class="text-[color:var(--fg-faint)] transition-transform duration-200 group-hover:translate-x-1">→</span>
                </button>
              </div>
            </section>
          </div>
        </section>

        <LyricResults v-if="byLine" :query="lineQuery" @catalog="openCatalog" />
        <div v-else-if="loading" class="mt-6">
          <q-spinner size="24px" color="primary" />
        </div>

        <div v-else-if="searchFailed" class="mt-6 flex flex-wrap items-center gap-3" role="alert">
          Не удалось загрузить результаты.
          <button type="button" class="action-button" @click="run"><Icon name="ph:arrows-clockwise" :size="16" />Повторить поиск</button>
        </div>

        <template v-else-if="result">
          <nav v-if="categories.length > 1" class="mt-5 flex gap-5 overflow-x-auto border-0 border-b border-solid border-[color:var(--line)]">
            <button v-for="tab in categories" :key="tab.id" :aria-pressed="category === tab.id"
              class="shrink-0 border-0 border-b-2 border-solid border-transparent px-0 py-2 text-[calc(12px*var(--text-scale,1))] font-medium text-[color:var(--fg-dim)] transition-colors duration-200 hover:text-[color:var(--fg)] aria-pressed:border-[color:var(--accent)] aria-pressed:text-[color:var(--fg)]"
              @click="category = tab.id">{{ tab.label }} <span v-if="tab.id" class="ml-1 text-xs tabular-nums text-[color:var(--fg-faint)]">{{ tab.count }}</span></button>
          </nav>
          <Transition mode="out-in" enter-active-class="transition duration-200 ease-out" leave-active-class="transition-opacity duration-100" enter-from-class="translate-y-1 opacity-0" leave-to-class="opacity-0">
            <div :key="category">
          <template v-if="result.tracks.length && (category === 0 || category === 1)">
            <div class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em] mt-6 mb-2">Треки</div>
            <LazyTracks v-slot="{ item, index }" :items="visibleTracks">
              <TrackRow :track="item" :index="index" @play="playFrom(index)" />
            </LazyTracks>
            <button v-if="visibleTracks.length < result.tracks.length" class="mt-2 border-0 px-3 py-1.5 text-[calc(12px*var(--text-scale,1))] text-[color:var(--accent)] hover:underline" @click="category = 1">Все треки →</button>
          </template>

          <template v-if="result.artists.length && (category === 0 || category === 2)">
            <div class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em] mt-6 mb-4">Артисты</div>
            <div class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)]">
              <div v-for="a in result.artists" :key="a.id" class="flex-none">
                <div
                  class="text-center rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] ease-[ease] hover:bg-[var(--surface)] w-full min-w-0"
                  @click="router.push(`/artist/${a.id}`)"
                >
                  <div class="rounded-full overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block w-[100%] aspect-square">
                    <img
                      v-if="avatarOf(a)"
                      loading="lazy"
                      decoding="async"
                      :src="avatarOf(a) ?? undefined"
                    />
                    <Icon v-else name="ph:users-three" :size="24" class="text-[color:var(--fg-faint)]" />
                  </div>
                  <div v-copyable class="text-[calc(13px*var(--text-scale,1))] font-medium truncate mt-2">{{ a.name }}</div>
                </div>
              </div>
            </div>
          </template>

          <template v-if="genius.ready && genius.people.length && (category === 0 || category === 4)">
            <div class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em] mt-6 mb-4">Авторы и продюсеры</div>
            <div class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)]">
              <div v-for="p in genius.people" :key="p.id" class="flex-none">
                <div
                  class="text-center rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] ease-[ease] hover:bg-[var(--surface)] w-full min-w-0"
                  @click="openPerson(p.id)"
                >
                  <div class="rounded-full overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block w-[100%] aspect-square">
                    <img
                      v-if="p.image"
                      loading="lazy"
                      decoding="async"
                      :src="p.image"
                    />
                    <Icon v-else name="ph:users-three" :size="24" class="text-[color:var(--fg-faint)]" />
                  </div>
                  <div v-copyable class="text-[calc(13px*var(--text-scale,1))] font-medium truncate mt-2">{{ p.name }}</div>
                  <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))]">
                    {{ p.verified ? "genius · ✓" : "genius" }}
                  </div>
                </div>
              </div>
            </div>
          </template>

          <template v-if="result.albums.length && (category === 0 || category === 3)">
            <div class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em] mt-6 mb-4">Альбомы</div>
            <div class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)]">
              <div v-for="al in result.albums" :key="al.id" class="flex-none">
                <div
                  class="rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] ease-[ease] hover:bg-[var(--surface)] w-full min-w-0"
                  @click="router.push(`/album/${al.id}`)"
                >
                  <div class="!rounded-[var(--art-radius)] rounded-[var(--radius-item)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block w-[100%] aspect-square">
                    <img
                      loading="lazy"
                      decoding="async"
                      v-if="al.cover_url"
                      :src="al.cover_url"
                    />
                    <Icon v-else name="ph:images" :size="24" class="text-[color:var(--fg-faint)]" />
                  </div>
                  <div v-copyable class="text-[calc(13px*var(--text-scale,1))] font-medium truncate mt-2">{{ al.title }}</div>
                  <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))]">{{ al.year || "" }}</div>
                </div>
              </div>
            </div>
          </template>

          <div
            v-if="
              !result.tracks.length &&
              !result.artists.length &&
              !result.albums.length && !(genius.ready && genius.people.length)
            "
            class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))] mt-6"
          >
            Ничего не нашлось
          </div>
            </div>
          </Transition>
        </template>
      </div>
    </q-scroll-area>
  </q-page>
</template>

<script setup lang="ts">
import { useStatsStore } from "@/stores/stats";
import { useLibraryStore } from "@/stores/library";
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import LyricResults from "@/components/common/LyricResults.vue";
import LazyTracks from "@/components/common/LazyTracks.vue";
import TrackRow from "@/components/common/TrackRow.vue";
import { api } from "@/api/client";
import type { Artist, SearchResult } from "@/api/types";
import { cachedAvatar, fetchAvatars } from "@/lib/artistAvatar";
import { vCopyable } from "@/lib/copyable";
import { usePlayerStore } from "@/stores/player/index";
import { useGeniusStore } from "@/stores/genius";

const route = useRoute();
const router = useRouter();
const player = usePlayerStore();
const genius = useGeniusStore();

const text = ref("");
const searchInput = ref<HTMLInputElement>();
const modes = [{ label: "В каталоге", line: false }, { label: "По строке", line: true }];
const byLine = ref(route.query.mode === "lyrics");
const lineQuery = ref("");

function switchMode(line: boolean) {
  if (line !== byLine.value) {
    searchRequest++;
    clearTimeout(suggestTimer);
    suggestions.value = [];
    result.value = null;
    searchFailed.value = loading.value = false;
    byLine.value = line;
    lineQuery.value = "";
  }
  searchInput.value?.focus();
}

function openCatalog(value: string) {
  switchMode(false);
  text.value = value;
  submit();
}
const result = ref<SearchResult | null>(null);
const category = ref(0);
const categories = computed(() => [
  { id: 0, label: "Все", count: 1 },
  { id: 1, label: "Треки", count: result.value?.tracks.length },
  { id: 2, label: "Артисты", count: result.value?.artists.length },
  { id: 3, label: "Альбомы", count: result.value?.albums.length },
  { id: 4, label: "Авторы", count: genius.ready ? genius.people.length : 0 },
].filter(tab => tab.count));
const visibleTracks = computed(() => {
  const tracks = result.value?.tracks ?? [];
  return category.value === 0 && categories.value.length > 2 ? tracks.slice(0, 5) : tracks;
});
const stats = useStatsStore();
const library = useLibraryStore();
const genres = ["Инди", "Поп", "Рок", "Хип-хоп", "Электроника", "Джаз", "Классика", "Метал", "Соул", "Эмбиент"];
const discoveries = computed(() => {
  const seen = new Set<string>();
  const entries = [];
  for (let i = stats.events.length - 1; i >= 0 && entries.length < 5; i--) {
    const event = stats.events[i];
    if (event.seconds < 20 || seen.has(event.id)) continue;
    seen.add(event.id);
    entries.push({ key: event.id, title: event.title, subtitle: event.artist, cover: event.cover, path: "" });
  }
  return entries;
});
const suggestionsFromMusic = computed(() => discoveries.value.length ? discoveries.value : [
  { key: "liked", title: "Мне нравится", subtitle: "Любимые треки", cover: null, path: "/liked" },
  ...library.visiblePlaylists.slice(0, 4).map(p => ({
    key: String(p.kind), title: p.title, subtitle: "Плейлист", cover: p.cover_url, path: "/playlists/" + p.kind,
  })),
  { key: "library", title: "Поиск по библиотеке", subtitle: "Треки из плейлистов", cover: null, path: "/library" },
]);
const historyKey = "mashiro.search." + (library.storageUid ?? "local");
const recent = ref<string[]>([]);
try {
  const saved: unknown = JSON.parse(sessionStorage.getItem(historyKey) || "[]");
  if (Array.isArray(saved)) recent.value = saved.filter(item => typeof item === "string").slice(0, 8);
} catch {}

function updateRecent(terms: string[]) {
  recent.value = terms.slice(0, 8);
  try {
    sessionStorage.setItem(historyKey, JSON.stringify(recent.value));
  } catch {}
}

const loading = ref(false);
const searchFailed = ref(false);
let searchRequest = 0;
const avatars = ref<Record<string, string | null>>({});

function avatarOf(artist: Artist): string | null {
  return artist.cover_url || avatars.value[artist.id] || null;
}

async function loadAvatars(artists: Artist[]) {
  const missing = artists.filter((a) => !a.cover_url);
  if (!missing.length) return;
  const next: Record<string, string | null> = { ...avatars.value };
  for (const artist of missing) {
    const cached = cachedAvatar(artist.id);
    if (cached) next[artist.id] = cached;
  }
  avatars.value = next;
  const loaded = await fetchAvatars(missing.map((a) => a.id));
  avatars.value = { ...avatars.value, ...loaded };
}

function playFrom(i: number) {
  const tracks = result.value?.tracks || [];
  if (tracks.length) void player.playQueue(tracks, i);
}

const suggestions = ref<string[]>([]);
const suggestOpen = ref(false);
let suggestTimer: ReturnType<typeof setTimeout> | undefined;
let blurTimer: ReturnType<typeof setTimeout> | undefined;

function openSuggest() {
  clearTimeout(blurTimer);
  suggestOpen.value = true;
}

function closeSuggest() {
  suggestOpen.value = false;
}

function closeSuggestSoon() {
  blurTimer = setTimeout(closeSuggest, 120);
}

function clearQuery() {
  searchRequest++;
  searchFailed.value = false;
  loading.value = false;
  text.value = "";
  lineQuery.value = "";
  suggestions.value = [];
  result.value = null;
}

function pick(hint: string) {
  clearTimeout(blurTimer);
  text.value = hint;
  suggestions.value = [];
  suggestOpen.value = false;
  void run();
}

function submit() {
  suggestions.value = [];
  suggestOpen.value = false;
  void run();
}

watch(text, (value) => {
  clearTimeout(suggestTimer);
  const q = value.trim();
  if (loading.value) {
    searchRequest++;
    loading.value = false;
  }
  if (!q) {
    clearQuery();
    return;
  }
  if (byLine.value) {
    if (q !== lineQuery.value) lineQuery.value = "";
    return;
  }
  if (q.length < 2) {
    suggestions.value = [];
    return;
  }
  suggestTimer = setTimeout(() => {
    void api
      .searchSuggest(q)
      .then((list) => {
        if (byLine.value || text.value.trim() !== q) return;
        suggestions.value = list.filter(
          (hint) => hint.toLowerCase() !== q.toLowerCase(),
        );
      })
      .catch(() => {
        if (text.value.trim() === q) suggestions.value = [];
      });
  }, 220);
}, { flush: "sync" });

async function run() {
  const q = text.value.trim();
  if (byLine.value) {
    lineQuery.value = q;
    return;
  }
  if (!q) return;
  clearTimeout(suggestTimer);
  const request = ++searchRequest;
  loading.value = true;
  searchFailed.value = false;
  void genius.searchPeople(q);
  try {
    const found = await api.search(q);
    if (request !== searchRequest || text.value.trim() !== q) return;
    category.value = 0;
    updateRecent([q, ...recent.value.filter(term => term.toLowerCase() !== q.toLowerCase())]);
    result.value = found;
    void loadAvatars(found.artists);
  } catch {
    if (request === searchRequest) searchFailed.value = true;
  } finally {
    if (request === searchRequest) loading.value = false;
  }
}

function openPerson(id: number) {
  void router.push({ name: "genius-artist", params: { id: String(id) } });
}

// MainLayout keys the page by fullPath, so a new search mounts a fresh page.
onMounted(() => {
  if (byLine.value) searchInput.value?.focus();
  const q = route.query.q;
  if (typeof q === "string" && q) {
    text.value = q;
    void run();
  }
});
onBeforeUnmount(() => {
  searchRequest++;
  clearTimeout(suggestTimer);
  clearTimeout(blurTimer);
});
</script>
