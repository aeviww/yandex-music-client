<template>
  <div class="flex h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] flex-col px-[var(--page-padding)] py-0 !min-h-0 !overflow-hidden">
    <div class="flex items-end justify-between gap-[16px] min-w-0 pt-[var(--page-top-gap)] px-0 pb-[14px] max-[1024px]:gap-4">
      <div>
        <div class="text-[length:var(--page-title)] font-semibold tracking-[-0.045em] leading-[1.12]">Поиск по библиотеке</div>
        <p class="mt-[6px] mx-0 mb-0 text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))]">
          <span v-if="loading" role="status">Загружаю библиотеку… <span v-if="total">{{ done }} из {{ total }}</span></span>
          <span v-else>{{ index.length }} уникальных треков из {{ sources.length }} источников</span>
        </p>
      </div>
      <router-link to="/local" class="!text-[color:var(--accent)] text-[13px] py-2 hover:!underline">Музыка на компьютере</router-link>
      <button class="inline-flex items-center justify-center gap-[7px] h-[32px] px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-[background,border-color,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none" :disabled="loading" @click="reload(true)">
        Обновить
      </button>
    </div>

    <div class="flex flex-auto flex-col min-h-0 overflow-hidden">
      <div
        ref="toolsRef"
        class="flex-none min-h-0 will-change-transform translate-y-[calc(attr(data-offset_px)*-1)] mb-[calc(attr(data-offset_px)*-1)]"
        :data-offset="toolsOffset"
      >
        <div class="flex flex-col gap-[10px] pb-[10px]">
          <input
            v-model="query"
            class="w-full !h-11 flex items-center gap-[8px] px-[12px] py-0 rounded-[var(--radius-item)] bg-[var(--surface)] border border-solid border-transparent transition-[border-color,background] duration-[140ms] focus-within:border-[color:color-mix(in_srgb,var(--fg)_22%,transparent)] focus-within:bg-[var(--surface-2)] [&_input]:flex-1 [&_input]:min-w-0 [&_input]:border-0 [&_input]:bg-transparent [&_input]:outline-none [&_input]:text-[color:var(--fg)] [&_input]:text-[13px] [&_input::placeholder]:text-[color:var(--fg-faint)] [&_select]:w-full [&_select]:border-0 [&_select]:bg-transparent [&_select]:outline-none [&_select]:text-[color:var(--fg)] [&_select]:text-[13px] [&_select]:cursor-pointer"
            placeholder="Название, исполнитель или альбом…"
          />

          <div class="flex flex-wrap items-center gap-[8px]">
            <FilterSelect v-model="source" :options="sourceOptions" />

            <FilterSelect v-model="artist" :options="artistOptions" />

            <SortMenu v-model="sort" :options="sortOptions" />

            <label class="flex flex-col gap-[2px] min-w-[clamp(100px,14vw,190px)]">
              <span class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))]">
                Длительность: {{ minMinutes }}-{{ maxMinutes }} мин
              </span>
              <q-range
                v-model="duration"
                :min="0"
                :max="20"
                :step="1"
                dense
                color="primary"
              />
            </label>

            <button
              class="inline-flex items-center justify-center gap-[7px] h-[32px] px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-[background,border-color,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
              :class="
                onlyLiked
                  ? 'border-[color:var(--accent)] text-[color:var(--fg)]'
                  : ''
              "
              @click="onlyLiked = !onlyLiked"
            >
              Только любимые
            </button>
            <button class="inline-flex items-center justify-center gap-[7px] h-[32px] px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-[background,border-color,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none" @click="resetFilters">Сбросить</button>
          </div>
        </div>

        <div class="flex items-center gap-[10px] pb-[8px]">
          <span class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))]">Найдено треков: {{ results.length }}</span>
          <button
            class="inline-flex items-center justify-center gap-[7px] h-[34px] px-[18px] py-0 border-0 rounded-[var(--radius-control)] bg-[var(--accent)] text-[color:var(--on-accent)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-opacity duration-[120ms] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
            :disabled="!results.length"
            @click="playAll(0)"
          >
            Слушать найденное
          </button>
        </div>
      </div>

      <div v-if="loading && !index.length" class="flex flex-wrap justify-center py-10">
        <q-spinner size="24px" color="grey-6" />
      </div>

      <div v-else-if="!results.length" class="p-4 text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))]">
        Ничего не нашлось. Попробуй другой запрос или сбрось фильтры.
      </div>

      <q-virtual-scroll
        v-else
        v-slot="{ item, index: i }"
        :items="resultTracks"
        :virtual-scroll-item-size="46"
        :virtual-scroll-slice-size="20"
        class="flex-auto min-h-0 overflow-y-auto overscroll-contain pb-[20px]"
        @scroll.passive="onListScroll"
      >
          <div
            :key="item.id"
            class="flex items-center gap-[10px] px-[8px] py-[5px] rounded-[calc(var(--radius)*0.75)] cursor-pointer hover:bg-[var(--hover)]"
            :class="
              player.current?.id === item.id
                ? 'text-[color:var(--accent)]'
                : ''
            "
            @dblclick="playAll(i)"
          >
            <div class="!rounded-[var(--art-radius)] w-[36px] h-[36px] rounded-[var(--radius-control)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block" @click="playAll(i)">
              <img v-if="item.cover_url" :src="item.cover_url" loading="lazy" />
              <Icon v-else name="mingcute:music-line" :size="15" class="text-[color:var(--fg-faint)]" />
            </div>
            <div class="min-w-0 flex-1 min-w-[0]"  @click="playAll(i)">
              <div class="truncate text-[calc(13px*var(--text-scale,1))]"><TrackTitle :track="item" /></div>
              <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">
                <ArtistsLine :artists="item.artists" :limit="2" />
              </div>
            </div>
            <span
              v-if="sourceMap.get(item.id)?.length"
              class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate cursor-pointer hover:text-[color:var(--fg)] hover:underline"
              :title="sourceTitle(item.id)"
              @click.stop
            >
              {{ sourceOf(item.id) }}
              <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" class="bg-[var(--surface-2)] border border-solid border-[var(--line)] rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]" anchor="bottom middle" self="top middle">
                <div class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[220px]">
                  <div
                    v-for="src in sourceMap.get(item.id)"
                    :key="src"
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="openSource(src, item.id)"
                  >
                    <Icon name="mingcute:playlist-2-line" :size="16" />
                    <span class="truncate">Открыть: {{ src }}</span>
                  </div>
                </div>
              </q-menu>
            </span>
            <span v-else class="max-w-[170px] flex-none text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate" />
            <span class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))]">
              {{ formatDuration(item.duration_ms || 0) }}
            </span>
            <div class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[var(--radius-control)]">
              <Icon name="mingcute:more-2-fill" :size="17" />
              <TrackMenu :track="item" />
            </div>
            <TrackMenu :context-menu="true" :track="item" />
          </div>
      </q-virtual-scroll>
    </div>
  </div>
</template>

<script setup lang="ts">
import SortMenu from "@/components/common/SortMenu.vue";
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import { Notify } from "quasar";
import { useRouter } from "vue-router";
import ArtistsLine from "@/components/common/ArtistsLine.vue";
import FilterSelect from "@/components/common/FilterSelect.vue";
import TrackMenu from "@/components/common/TrackMenu.vue";
import TrackTitle from "@/components/common/TrackTitle.vue";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import { readCache, writeCache } from "@/lib/cache";
import { artistNames, formatDuration } from "@/lib/format";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";

interface Entry {
  track: Track;
  sources: string[];
  search: string;
  artist: string;
}

const library = useLibraryStore();
const player = usePlayerStore();
const router = useRouter();

const index = shallowRef<Entry[]>([]);
const collator = new Intl.Collator("ru");
let disposed = false;
const loading = ref(false);
const done = ref(0);
const total = ref(0);

const query = ref("");
const source = ref("");
const artist = ref("");
const sort = ref("title");
const onlyLiked = ref(false);
const duration = ref({ min: 0, max: 20 });
const toolsRef = ref<HTMLElement | null>(null);
const toolsOffset = ref(0);


function onListScroll(event: Event) {
  const target = event.target as HTMLElement | null;
  if (!target) return;
  const height = toolsRef.value?.offsetHeight ?? 0;
  toolsOffset.value = Math.min(Math.max(target.scrollTop, 0), height);
}

const minMinutes = computed(() => duration.value.min);
const maxMinutes = computed(() =>
  duration.value.max >= 20 ? "∞" : duration.value.max,
);

const sources = computed(() =>
  [...new Set(index.value.flatMap((entry) => entry.sources))].sort((a, b) =>
    collator.compare(a, b),
  ),
);

const artists = computed(() =>
  [
    ...new Set(
      index.value.flatMap((entry) =>
        entry.track.artists.map((a) => a.name).filter(Boolean),
      ),
    ),
  ]
    .sort((a, b) => collator.compare(a, b))
    .slice(0, 400),
);

const sourceOptions = computed(() => [
  { value: "", label: "Все источники" },
  ...sources.value.map((value) => ({ value, label: value })),
]);

const artistOptions = computed(() => [
  { value: "", label: "Все исполнители" },
  ...artists.value.map((value) => ({ value, label: value })),
]);

const sortOptions = [
  { id: "title", label: "По названию" },
  { id: "artist", label: "По исполнителю" },
  { id: "shortest", label: "Сначала короткие" },
  { id: "longest", label: "Сначала длинные" },
];

const results = computed(() => {
  const text = query.value.trim().toLowerCase();
  const words = text.split(/\s+/).filter(Boolean);
  const min = duration.value.min * 60000;
  const max = duration.value.max >= 20 ? Infinity : duration.value.max * 60000;

  const rows = index.value.filter((entry) => {
    if (source.value && !entry.sources.includes(source.value)) return false;
    if (
      artist.value &&
      !entry.track.artists.some((a) => a.name === artist.value)
    )
      return false;
    if (onlyLiked.value && !library.liked(entry.track.id)) return false;
    const ms = entry.track.duration_ms ?? 0;
    if (ms && (ms < min || ms > max)) return false;
    return words.every((w) => entry.search.includes(w));
  });

  const sorted = rows;
  if (sort.value === "title")
    sorted.sort((a, b) => collator.compare(a.track.title, b.track.title));
  else if (sort.value === "artist")
    sorted.sort((a, b) =>
      collator.compare(a.artist, b.artist),
    );
  else if (sort.value === "shortest")
    sorted.sort(
      (a, b) => (a.track.duration_ms ?? 0) - (b.track.duration_ms ?? 0),
    );
  else
    sorted.sort(
      (a, b) => (b.track.duration_ms ?? 0) - (a.track.duration_ms ?? 0),
    );

  return sorted;
});

const resultTracks = computed(() => results.value.map((entry) => entry.track));

const sourceMap = computed(() => {
  const map = new Map<string, string[]>();
  for (const entry of results.value) map.set(entry.track.id, entry.sources);
  return map;
});

function sourceOf(id: string): string {
  const list = sourceMap.value.get(id);
  if (!list?.length) return "";
  if (list.length === 1) return list[0]!;
  return `${list[0]!} +${list.length - 1}`;
}

function sourceTitle(id: string): string {
  return sourceMap.value.get(id)?.join(", ") ?? "";
}

const sourceKinds = computed(() => {
  const map = new Map<string, number>();
  for (const pl of library.playlists) map.set(pl.title, pl.kind);
  return map;
});

function openSource(src: string, trackId: string) {
  if (src === "Мне нравится") {
    void router.push("/liked");
    return;
  }
  const kind = sourceKinds.value.get(src);
  if (kind == null) return;
  void router.push({ path: `/playlists/${kind}`, query: { track: trackId } });
}

function resetFilters() {
  query.value = "";
  source.value = "";
  artist.value = "";
  onlyLiked.value = false;
  duration.value = { min: 0, max: 20 };
}

function playAll(startIndex: number) {
  if (!resultTracks.value.length) return;
  void player.playQueue(resultTracks.value, startIndex);
}

function toEntry(track: Track, source: string): Entry {
  const artist = artistNames(track.artists);
  return {
    track,
    artist,
    sources: [source],
    search: `${track.title} ${artist} ${
      track.album_title ?? ""
    }`.toLowerCase(),
  };
}

function mergeEntries(target: Map<string, Entry>, rows: Entry[]): void {
  for (const row of rows) {
    const found = target.get(row.track.id);
    if (!found) {
      target.set(row.track.id, row);
      continue;
    }
    for (const name of row.sources) {
      if (!found.sources.includes(name)) found.sources.push(name);
    }
  }
}

async function loadSource(
  kind: number | "liked",
  force: boolean,
): Promise<Track[]> {
  const key = kind === "liked" ? "liked.tracks" : `playlist.${kind}`;
  if (!force) {
    const cached = readCache<Track[]>(key);
    if (cached && Array.isArray(cached) && cached.length)
      return cached;
  }
  try {
    const tracks =
      kind === "liked"
        ? await api.likedTracks()
        : await api.playlistTracks(kind);
    writeCache(key, tracks);
    return tracks;
  } catch {
    return [];
  }
}

async function reload(force = false) {
  if (loading.value) return;
  loading.value = true;
  done.value = 0;

  total.value = 0;
  try {
    await nextPaint();
    if (disposed) return;
    if (!library.playlists.length) await library.init();

    const jobs: Array<{ kind: number | "liked"; title: string }> = [
      { kind: "liked", title: "Мне нравится" },
      ...library.playlists.map((pl) => ({ kind: pl.kind, title: pl.title })),
    ];
    total.value = jobs.length;
    const collected = new Map<string, Entry>();
    let cursor = 0;
    let deadline = performance.now() + 8;

    async function worker() {
      while (!disposed) {
        const job = jobs[cursor++];
        if (!job) return;
        const tracks = await loadSource(job.kind, force);
        if (disposed) return;
        for (let i = 0; i < tracks.length; i += 250) {
          mergeEntries(collected, tracks.slice(i, i + 250).map(track => toEntry(track, job.title)));
          if (performance.now() >= deadline) {
            await nextPaint();
            if (disposed) return;
            deadline = performance.now() + 8;
          }
        }
        done.value++;
      }
    }

    await Promise.all([worker(), worker(), worker()]);
    if (disposed) return;
    index.value = [...collected.values()];
    if (force) Notify.create({ message: "Библиотека обновлена" });
  } catch {
    if (!disposed) Notify.create({ message: "Не удалось загрузить библиотеку" });
  } finally {
    loading.value = false;
  }
}

function nextPaint() {
  return new Promise<void>(resolve => requestAnimationFrame(() => setTimeout(resolve, 0)));
}

onBeforeUnmount(() => {
  disposed = true;
});

onMounted(() => {
  void reload(false);
});
</script>
