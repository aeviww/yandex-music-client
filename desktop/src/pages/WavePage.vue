<template>
  <q-page class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !p-0 !overflow-hidden">
    <div class="flex-auto min-h-0 overscroll-contain overflow-x-hidden overflow-y-auto">
      <div class="mx-auto flex w-full max-w-[1160px] flex-col gap-[var(--space)] px-[var(--page-padding)] pb-10 pt-[var(--page-top-gap)]">
        <header class="relative isolate flex h-[clamp(220px,36vh,370px)] shrink-0 items-center justify-center">
          <MusicPins :pin="wavePin" class="absolute right-6 top-6 z-10" />
          <WaveBackdrop :artwork="coverUrl" :playing="player.isPlaying" />
          <h1 class="relative m-0 min-w-0 max-w-[86%] text-[length:var(--release-title)] font-semibold leading-tight tracking-[-0.035em]">
            <button type="button" class="group flex max-w-full items-center gap-2.5 border-0 bg-transparent p-2 text-inherit transition-transform duration-300 ease-out hover:scale-[1.035] active:scale-95 disabled:opacity-70" :disabled="player.loading" :aria-label="primaryLabel + ' · ' + stationName" @click="onPrimary">
              <q-spinner v-if="player.loading" size="1em" />
              <Icon v-else :name="primaryIcon" :size="32" class="shrink-0" />
              <span class="truncate">{{ stationName }}</span>
            </button>
          </h1>
          <div v-if="player.waveActive && player.current" class="absolute inset-x-0 bottom-[9%] flex items-center justify-center gap-2">
            <div class="flex min-w-0 max-w-[52%] items-center gap-2.5">
              <img v-if="coverUrl" :src="coverUrl" alt="" class="size-8 shrink-0 rounded-[var(--art-radius)] object-cover" />
              <div class="min-w-0 text-xs leading-4">
                <div class="truncate font-medium">{{ currentTitle }}</div>
                <div class="truncate text-[color:var(--fg-dim)]"><ArtistsLine :artists="player.current.artists" :limit="3" /></div>
              </div>
              <TrackMenu :context-menu="true" :track="player.current" />
            </div>
            <div class="flex shrink-0 items-center">
              <button type="button" class="grid size-8 place-items-center rounded-full border-0 text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)] aria-pressed:text-[color:var(--accent)]" :aria-pressed="liked" :title="liked ? 'Убрать из избранного' : 'Нравится'" @click="player.like()">
                <Icon :name="liked ? 'ph:heart-fill' : 'ph:heart'" :size="17" />
              </button>
              <button type="button" class="grid size-8 place-items-center rounded-full border-0 text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)]" title="Не нравится" @click="player.dislike()">
                <Icon name="ph:heart-break" :size="16" />
              </button>
              <button type="button" class="grid size-8 place-items-center rounded-full border-0 text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)]" title="Следующий" @click="player.next(false)">
                <Icon name="ph:skip-forward-fill" :size="17" />
              </button>
            </div>
          </div>
        </header>

        <p v-if="errorText" class="flex items-center justify-between m-0 px-[14px] py-[11px] rounded-[var(--radius)] bg-[var(--surface)] text-[color:var(--fg-dim)] text-[12.5px] gap-[12px] [&_button]:border-0 [&_button]:text-[color:var(--fg)] [&_button]:cursor-pointer [&_button]:text-[12.5px] [&_button]:font-semibold [&_button]:underline [&_button]:underline-offset-[3px] [&_button]:bg-transparent">
          {{ errorText }}
          <button type="button" @click="refresh">Обновить</button>
        </p>

        <div class="relative flex items-center min-w-0">
          <button
            v-show="canScrollLeft"
            type="button"
            class="absolute left-[0] z-[2] top-[50%] grid w-[26px] h-[26px] border border-solid border-[color:var(--line)] rounded-full bg-[var(--bg)] text-[color:var(--fg)] cursor-pointer place-items-center [transform:translateY(-50%)] transition-[background,border-color] duration-[140ms] ease-[ease] hover:border-transparent hover:bg-[var(--surface-2)]"
            aria-label="Прокрутить влево"
            @click="scrollStations(-1)"
          >
            <Icon name="ph:caret-left" :size="15" />
          </button>

          <nav
            ref="chipsEl"
            class="flex flex-1 overflow-x-auto pb-[2px] gap-[7px] touch-pan-y select-none [scrollbar-width:none] [overscroll-behavior-x:contain] [-webkit-user-select:none] [&::-webkit-scrollbar]:hidden"
            :class="[
              dragging
                ? 'cursor-grabbing [scroll-snap-type:none] [&>button]:pointer-events-none'
                : 'cursor-grab [scroll-snap-type:x_proximity]',
              canScrollLeft && canScrollRight
                ? '[mask-image:linear-gradient(to_right,transparent_0,#000_26px,#000_calc(100%_-_26px),transparent_100%)]'
                : canScrollLeft
                  ? '[mask-image:linear-gradient(to_right,transparent_0,#000_26px)]'
                  : canScrollRight
                    ? '[mask-image:linear-gradient(to_right,#000_calc(100%_-_26px),transparent_100%)]'
                    : '',
            ]"
            @pointerdown="onDragStart"
            @wheel="onChipsWheel"
            @scroll="updateEdges"
          >
            <button
              v-for="item in stations"
              :key="item.id"
              type="button"
              class="h-[30px] flex-none px-3 py-0 border-0 bg-[var(--surface)] rounded-full text-[color:var(--fg-dim)] cursor-pointer text-[12.5px] font-[560] whitespace-nowrap [scroll-snap-align:start] transition-[background,color,border-color] duration-[140ms] ease-[ease] hover:border-transparent hover:bg-[var(--surface-2)] hover:text-[color:var(--fg)]"
              :class="{ '!border-transparent !bg-[var(--fg)] !text-[color:var(--bg)]': isActiveStation(item) }"
              :aria-pressed="isActiveStation(item)"
              @click="onChipClick(item)"
            >
              {{ item.name }}
            </button>
          </nav>

          <button
            v-show="canScrollRight"
            type="button"
            class="absolute right-[0] z-[2] top-[50%] grid w-[26px] h-[26px] border border-solid border-[color:var(--line)] rounded-full bg-[var(--bg)] text-[color:var(--fg)] cursor-pointer place-items-center [transform:translateY(-50%)] transition-[background,border-color] duration-[140ms] ease-[ease] hover:border-transparent hover:bg-[var(--surface-2)]"
            aria-label="Прокрутить вправо"
            @click="scrollStations(1)"
          >
            <Icon name="ph:caret-right" :size="15" />
          </button>
        </div>

        <div class="grid min-w-0 items-start gap-x-9 gap-y-6 border-0 border-t border-solid border-[color:var(--line)] pt-5" :class="settingsGroups.length && queueWindow.length ? 'min-[1200px]:grid-cols-[minmax(0,0.9fr)_minmax(0,1.1fr)]' : 'grid-cols-1'">
          <section v-if="settingsGroups.length" class="min-w-0">
            <div class="mb-4 flex items-center justify-between">
              <h2 class="m-0 text-[length:var(--section-title)] font-semibold leading-tight tracking-tight">Настроить волну</h2>
              <button v-if="hasActiveFilters" type="button" class="inline-flex items-center gap-1 border-0 text-xs text-[color:var(--fg-dim)] hover:text-[color:var(--accent)]" @click="resetFilters">
                <Icon name="ph:arrows-clockwise" :size="13" /> Сбросить
              </button>
            </div>
            <div class="grid gap-5" :class="{ 'min-[1000px]:grid-cols-3': !queueWindow.length }">
              <div v-for="group in settingsGroups" :key="group.key" role="group" :aria-label="group.label">
                <div class="mb-2 text-xs font-medium text-[color:var(--fg-dim)]">{{ group.label }}</div>
                <div class="flex flex-wrap gap-1.5">
                  <button v-for="option in group.options" :key="option.value" type="button"
                    :aria-pressed="group.current === option.value"
                    class="min-h-7 rounded-[var(--radius-control)] border-0 bg-[var(--surface)] px-2.5 py-1 text-[calc(12px*var(--text-scale,1))] text-[color:var(--fg-dim)] transition-colors duration-200 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] aria-pressed:bg-[color-mix(in_srgb,var(--accent)_14%,var(--surface))] aria-pressed:text-[color:var(--accent)]"
                    @click="applySetting(group.key,option.value)">
                    {{ option.name }}
                  </button>
                </div>
              </div>
            </div>
          </section>

          <section v-if="queueWindow.length" class="min-w-0">
            <div class="mb-3 flex items-center justify-between gap-3">
              <h2 class="m-0 text-[length:var(--section-title)] font-semibold leading-tight tracking-tight">{{ showPrevious ? "Уже звучали" : "Очередь" }}</h2>
              <button v-if="player.index > 0" class="border-0 text-xs text-[color:var(--fg-dim)] transition-colors hover:text-[color:var(--accent)]" @click="previous = !showPrevious">
                {{ showPrevious ? "К очереди" : "Уже звучали" }}
              </button>
            </div>
            <div
              v-for="item in queueWindow"
              :key="`${item.track.id}-${item.index}`"
              class="flex h-[var(--track-height)] items-center px-2 rounded-[var(--radius-item)] cursor-pointer gap-[11px] transition-[background] duration-[120ms] ease-[ease] hover:bg-[var(--surface)]"
              :class="{
                'bg-[var(--surface)]': item.index === player.index,
              }"
              @click="jumpTo(item.index)"
            >
              <span class="!rounded-[var(--art-radius)] grid overflow-hidden size-[34px] flex-none rounded-[var(--radius-control)] bg-[var(--surface-2)] place-items-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover">
                <img
                  v-if="item.track.cover_url"
                  :src="item.track.cover_url"
                  alt=""
                  loading="lazy"
                  decoding="async"
                />
                <Icon v-else name="ph:music-note" :size="14" class="text-[color:var(--fg-faint)]" />
              </span>
              <span class="flex min-w-0 flex-1 flex-col gap-[2px]">
                <span
                  class="overflow-hidden text-[13px] font-[540] text-ellipsis whitespace-nowrap"
                  :class="item.index === player.index ? '!text-[color:var(--accent)] font-[640]' : 'text-[color:var(--fg)]'"
                ><TrackTitle :track="item.track" /></span>
                <span class="overflow-hidden text-[color:var(--fg-faint)] text-[11.5px] text-ellipsis whitespace-nowrap">
                  <ArtistsLine :artists="item.track.artists" :limit="2" />
                </span>
              </span>
              <div v-if="item.index === player.index" class="flex shrink-0 items-center gap-1 [&_button]:grid [&_button]:size-7 [&_button]:place-items-center [&_button]:rounded-full [&_button]:border-0 [&_button:hover]:bg-[var(--hover)]" @click.stop>
                <template v-if="!player.waveActive">
                  <button type="button" class="text-[color:var(--fg-dim)] aria-pressed:text-[color:var(--accent)]" :aria-pressed="liked" :title="liked ? 'Убрать из избранного' : 'Нравится'" @click="player.like()">
                    <Icon :name="liked ? 'ph:heart-fill' : 'ph:heart'" :size="15" />
                  </button>
                  <button type="button" title="Не нравится" class="text-[color:var(--fg-dim)]" @click="player.dislike()">
                    <Icon name="ph:heart-break" :size="15" />
                  </button>
                  <button type="button" title="Следующий" class="text-[color:var(--fg-dim)]" @click="player.next(false)">
                    <Icon name="ph:skip-forward-fill" :size="15" />
                  </button>
                </template>
                <button type="button" class="text-[color:var(--accent)]" :title="player.isPlaying ? 'Пауза' : 'Продолжить'" @click="player.toggle()">
                  <Icon :name="player.isPlaying ? 'ph:pause-fill' : 'ph:play-fill'" :size="14" />
                </button>
              </div>
              <span v-if="item.track.duration_ms" class="text-[11px] tabular-nums text-[color:var(--fg-faint)]">{{ formatDuration(item.track.duration_ms) }}</span>
              <TrackMenu :context-menu="true" :track="item.track" />
            </div>
          </section>
        </div>
      </div>
    </div>
  </q-page>
</template>

<script setup lang="ts">
import type { MusicPin } from "@/stores/musicPins";
import MusicPins from "@/components/MusicPins.vue";
import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  watch,
} from "vue";
import WaveBackdrop from "@/components/player/WaveBackdrop.vue";
import { useLibraryStore } from "@/stores/library";
import { formatDuration } from "@/lib/format";
import { api } from "@/api/client";
import { Notify } from "quasar";
import type { StationInfo, Track, WheelItem } from "@/api/types";
import ArtistsLine from "@/components/common/ArtistsLine.vue";
import TrackMenu from "@/components/common/TrackMenu.vue";
import TrackTitle from "@/components/common/TrackTitle.vue";
import { readCache, swr } from "@/lib/cache";
import { usePlayerStore } from "@/stores/player/index";

const DEFAULT_STATION = "user:onyourwave";

function station(id: string, name: string): WheelItem {
  return {
    id,
    kind: "wave",
    name,
    description: null,
    cover_url: null,
    color: null,
    station: id,
    artists: [],
  };
}

const FALLBACK_STATIONS: WheelItem[] = [
  station(DEFAULT_STATION, "Моя волна"),
  station("personal:collection", "Коллекция"),
  station("mood:all", "По настроению"),
  station("genre:all", "По жанру"),
  station("activity:all", "Под занятие"),
];

const player = usePlayerStore();

const items = ref<WheelItem[]>([]);
const loadError = ref<string | null>(null);
const info = ref<StationInfo | null>(null);
let filterTimer: number | null = null;
let filterSeq = 0;
let pendingSnapshot: {
  moodEnergy: string | null;
  diversity: string | null;
  language: string | null;
} | null = null;

type SettingKey = "moodEnergy" | "diversity" | "language";

const settingsGroups = computed(() => {
  const data = info.value;
  if (!data) return [];
  const groups: Array<{
    key: SettingKey;
    label: string;
    current: string | null;
    options: Array<{ value: string; name: string; serialized_seed?: string; unspecified?: boolean }>;
  }> = [
    {
      key: "moodEnergy",
      label: "Настроение",
      current: player.waveSettings.moodEnergy ?? data.mood_energy,
      options: data.moods,
    },
    {
      key: "diversity",
      label: "Разнообразие",
      current: player.waveSettings.diversity ?? data.diversity,
      options: data.diversities,
    },
    {
      key: "language",
      label: "Язык",
      current: player.waveSettings.language ?? data.language,
      options: data.languages,
    },
  ];
  return groups.filter((group) => group.options.length > 1);
});

const hasActiveFilters = computed(() => {
  return settingsGroups.value.some((group) => {
    const cur = group.current;
    if (!cur) return false;
    const opt = group.options.find((o) => o.value === cur);
    if (opt?.unspecified) return false;
    return cur !== "all" && cur !== "default" && cur !== "any";
  });
});

async function loadInfo() {
  try {
    const data = await api.stationInfo(player.stationId ?? DEFAULT_STATION);
    info.value = data;
    if (data) {
      if (data.mood_energy && !player.waveSettings.moodEnergy) {
        player.waveSettings.moodEnergy = data.mood_energy;
      }
      if (data.diversity && !player.waveSettings.diversity) {
        player.waveSettings.diversity = data.diversity;
      }
      if (data.language && !player.waveSettings.language) {
        player.waveSettings.language = data.language;
      }
    }
  } catch {
    info.value = null;
  }
}

function findSeed(groupKey: SettingKey, val: string): string | null {
  const group = settingsGroups.value.find((g) => g.key === groupKey);
  const opt = group?.options.find((o) => o.value === val);
  if (opt?.unspecified) return null;
  if (opt?.serialized_seed) return opt.serialized_seed;
  if (groupKey === "moodEnergy" && val !== "all") return `settingMoodEnergy:${val}`;
  if (groupKey === "diversity" && val !== "default") return `settingDiversity:${val}`;
  if (groupKey === "language" && val !== "any") return `settingLanguage:${val}`;
  return null;
}

function scheduleFilterCommit(
  snapshot: {
    moodEnergy: string | null;
    diversity: string | null;
    language: string | null;
  },
) {
  if (!pendingSnapshot) {
    pendingSnapshot = snapshot;
  }
  if (filterTimer !== null) {
    window.clearTimeout(filterTimer);
    filterTimer = null;
  }
  const seq = ++filterSeq;
  filterTimer = window.setTimeout(async () => {
    filterTimer = null;
    const rollbackTo = pendingSnapshot ?? snapshot;
    try {
      const station = player.stationId ?? DEFAULT_STATION;
      const meVal = player.waveSettings.moodEnergy ?? "all";
      const divVal = player.waveSettings.diversity ?? "default";
      const langVal = player.waveSettings.language ?? "any";

      const seeds: string[] = [station];
      for (const seed of [
        findSeed("moodEnergy", meVal),
        findSeed("diversity", divVal),
        findSeed("language", langVal),
      ]) {
        if (seed && !seeds.includes(seed)) seeds.push(seed);
      }

      await player.updateWaveFilters({
        station,
        moodEnergy: meVal,
        diversity: divVal,
        language: langVal,
        seeds,
      });
      if (seq === filterSeq) pendingSnapshot = null;
    } catch {
      if (seq === filterSeq) {
        pendingSnapshot = null;
        player.waveSettings = { ...rollbackTo };
        if (info.value) {
          info.value.mood_energy = rollbackTo.moodEnergy;
          info.value.diversity = rollbackTo.diversity;
          info.value.language = rollbackTo.language;
        }
        Notify.create({
          type: "negative",
          message: "Не удалось обновить настройки волны",
        });
      }
    }
  }, 320);
}

function applySetting(key: SettingKey, value: string) {
  const currentData = info.value;
  const snapshot = {
    moodEnergy: player.waveSettings.moodEnergy ?? currentData?.mood_energy ?? "all",
    diversity: player.waveSettings.diversity ?? currentData?.diversity ?? "default",
    language: player.waveSettings.language ?? currentData?.language ?? "any",
  };

  player.waveSettings[key] = value;
  if (info.value) {
    if (key === "moodEnergy") info.value.mood_energy = value;
    else if (key === "diversity") info.value.diversity = value;
    else if (key === "language") info.value.language = value;
  }

  scheduleFilterCommit(snapshot);
}

function resetFilters() {
  const currentData = info.value;
  const snapshot = {
    moodEnergy: player.waveSettings.moodEnergy ?? currentData?.mood_energy ?? "all",
    diversity: player.waveSettings.diversity ?? currentData?.diversity ?? "default",
    language: player.waveSettings.language ?? currentData?.language ?? "any",
  };

  const defaultFor = (groupKey: SettingKey, fallback: string) => {
    const group = settingsGroups.value.find((g) => g.key === groupKey);
    const unspec = group?.options.find((o) => o.unspecified);
    return unspec?.value ?? fallback;
  };

  const me = defaultFor("moodEnergy", "all");
  const div = defaultFor("diversity", "default");
  const lang = defaultFor("language", "any");

  player.waveSettings = { moodEnergy: me, diversity: div, language: lang };
  if (info.value) {
    info.value.mood_energy = me;
    info.value.diversity = div;
    info.value.language = lang;
  }

  scheduleFilterCommit(snapshot);
}

const stations = computed(() => {
  const wheel = items.value.filter((item) => item?.kind === "wave" && !/встряхнуть/i.test(item.name ?? ""));
  const list = wheel.length ? wheel : FALLBACK_STATIONS;
  const base = list.some((item) => stationIdOf(item) === DEFAULT_STATION)
    ? list
    : [FALLBACK_STATIONS[0] as WheelItem, ...list];

  const currentSt = player.stationId;
  if (
    currentSt &&
    currentSt !== DEFAULT_STATION &&
    !/встряхнуть/i.test(player.stationName ?? "") &&
    !base.some((item) => stationIdOf(item) === currentSt)
  ) {
    const contextualChip: WheelItem = {
      id: currentSt,
      kind: "wave",
      name: player.stationName || "Контекстная волна",
      description: null,
      cover_url: null,
      color: null,
      station: currentSt,
      artists: [],
    };
    return [contextualChip, ...base];
  }

  return base;
});

const library = useLibraryStore();
const liked = computed(() => !!player.current && library.liked(player.current.id));
const errorText = computed(() => player.waveError || loadError.value);
const activeStation = computed(() => stations.value.find(isActiveStation));
const stationName = computed(() => activeStation.value?.name || "Моя волна");
const wavePin = computed<MusicPin>(() => {
  const station = player.stationId ?? DEFAULT_STATION;
  const settings = { ...player.waveSettings };
  const filters = [
    findSeed("moodEnergy", settings.moodEnergy ?? "all"),
    findSeed("diversity", settings.diversity ?? "default"),
    findSeed("language", settings.language ?? "any"),
  ].filter((value): value is string => !!value);
  const seeds = [...new Set([station, ...filters])];
  const labels = settingsGroups.value.flatMap(group => {
    const option = group.options.find(item => item.value === group.current);
    return option && findSeed(group.key, option.value) ? [option.name] : [];
  });
  return {
    kind: "wave",
    name: [stationName.value, ...labels].join(" · "),
    id: seeds.join(","),
    cover: activeStation.value?.cover_url,
    wave: { station, name: stationName.value, seeds, settings },
  };
});
const currentTitle = computed(() => player.current?.title ?? "");
const coverUrl = computed(() =>
  player.current?.cover_url || player.current?.cover_url_large || activeStation.value?.cover_url,
);

const previous = ref(false);
const showPrevious = computed(() => previous.value && player.index > 0);
watch(() => player.stationId, () => { previous.value = false; });

const primaryIcon = computed(() =>
  player.waveActive && player.isPlaying ? "ph:pause-fill" : "ph:play-fill",
);

const primaryLabel = computed(() => {
  if (!player.waveActive) return "Запустить";
  return player.isPlaying ? "Пауза" : "Продолжить";
});

const queueWindow = computed(() => {
  const queue = player.queue ?? [];
  const idx = player.index;
  const start = Math.max(0, showPrevious.value ? idx - 10 : idx);
  const end = Math.min(queue.length, showPrevious.value ? idx : idx + 13);
  const out: Array<{ track: Track; index: number }> = [];
  for (let i = start; i < end; i++) {
    const track = queue[i];
    if (track) out.push({ track, index: i });
  }
  return showPrevious.value ? out.reverse() : out;
});

function stationIdOf(item: WheelItem | undefined): string {
  if (!item) return DEFAULT_STATION;
  return item.station || item.id || DEFAULT_STATION;
}

function isActiveStation(item: WheelItem): boolean {
  return stationIdOf(item) === (player.stationId ?? DEFAULT_STATION);
}

function onPrimary() {
  if (!player.waveActive) void player.startWave();
  else player.toggle();
}

function playStation(item: WheelItem) {
  void player.startWave(stationIdOf(item), item.name);
}

const chipsEl = ref<HTMLElement | null>(null);
const dragging = ref(false);
const canScrollLeft = ref(false);
const canScrollRight = ref(false);

let activePointer: number | null = null;
let startX = 0;
let startScroll = 0;
let travelled = 0;
let lastX = 0;
let lastAt = 0;
let velocity = 0;
let glideFrame = 0;

function updateEdges() {
  const el = chipsEl.value;
  if (!el) return;
  const max = el.scrollWidth - el.clientWidth;
  canScrollLeft.value = el.scrollLeft > 4;
  canScrollRight.value = max > 4 && el.scrollLeft < max - 4;
}

function stopGlide() {
  if (glideFrame) cancelAnimationFrame(glideFrame);
  glideFrame = 0;
}

function glide() {
  const el = chipsEl.value;
  if (!el) return stopGlide();
  velocity *= 0.93;
  if (Math.abs(velocity) < 0.2) return stopGlide();
  el.scrollLeft -= velocity;
  updateEdges();
  glideFrame = requestAnimationFrame(glide);
}

function onDragMove(event: PointerEvent) {
  const el = chipsEl.value;
  if (!el || event.pointerId !== activePointer) return;
  const shift = event.clientX - startX;
  if (!dragging.value && Math.abs(shift) > 4) dragging.value = true;
  if (!dragging.value) return;
  travelled = Math.abs(shift);
  el.scrollLeft = startScroll - shift;
  const elapsed = event.timeStamp - lastAt;
  if (elapsed > 0) velocity = ((event.clientX - lastX) / elapsed) * 16;
  lastX = event.clientX;
  lastAt = event.timeStamp;
  updateEdges();
}

function onDragEnd(event: PointerEvent) {
  if (activePointer !== null && event.pointerId !== activePointer) return;
  window.removeEventListener("pointermove", onDragMove);
  window.removeEventListener("pointerup", onDragEnd);
  window.removeEventListener("pointercancel", onDragEnd);
  activePointer = null;
  if (dragging.value && Math.abs(velocity) > 0.6) glide();
  window.setTimeout(() => {
    dragging.value = false;
    travelled = 0;
  }, 0);
  updateEdges();
}

function onDragStart(event: PointerEvent) {
  const el = chipsEl.value;
  if (!el || event.button !== 0) return;
  if (el.scrollWidth <= el.clientWidth) return;
  stopGlide();
  activePointer = event.pointerId;
  startX = event.clientX;
  lastX = event.clientX;
  lastAt = event.timeStamp;
  startScroll = el.scrollLeft;
  travelled = 0;
  velocity = 0;
  window.addEventListener("pointermove", onDragMove);
  window.addEventListener("pointerup", onDragEnd);
  window.addEventListener("pointercancel", onDragEnd);
}

function onChipClick(item: WheelItem) {
  if (travelled > 6) return;
  playStation(item);
}

function onChipsWheel(event: WheelEvent) {
  const el = chipsEl.value;
  if (!el || el.scrollWidth <= el.clientWidth) return;
  const shift =
    Math.abs(event.deltaX) > Math.abs(event.deltaY)
      ? event.deltaX
      : event.deltaY;
  if (!shift) return;
  event.preventDefault();
  stopGlide();
  el.scrollLeft += shift;
  updateEdges();
}

function scrollStations(direction: number) {
  const el = chipsEl.value;
  if (!el) return;
  stopGlide();
  el.scrollBy({
    left: direction * Math.max(180, el.clientWidth * 0.8),
    behavior: "smooth",
  });
  window.setTimeout(updateEdges, 340);
}

function jumpTo(index: number) {
  const queue = player.queue ?? [];
  if (index < 0 || index >= queue.length) return;
  previous.value = false;
  player.index = index;
  void player.loadCurrent();
}

async function load() {
  const cached = readCache<WheelItem[]>("wave.wheel");
  if (cached?.length) items.value = cached;
  await swr<WheelItem[]>("wave.wheel", () => api.wheel(), {
    onData: (data) => {
      if (Array.isArray(data)) items.value = data;
      loadError.value = null;
    },
    onError: () => {
      if (!items.value.length) {
        loadError.value = "Не удалось загрузить список станций";
      }
    },
  });
}

function refresh() {
  loadError.value = null;
  void load();
}

let chipsResize: ResizeObserver | null = null;

watch(stations, () => {
  void nextTick(updateEdges);
});

watch(
  () => player.stationId,
  () => {
    void loadInfo();
  },
);

onMounted(() => {
  void loadInfo();
  void load();

  void nextTick(() => {
    updateEdges();
    const el = chipsEl.value;
    if (el && typeof ResizeObserver !== "undefined") {
      chipsResize = new ResizeObserver(updateEdges);
      chipsResize.observe(el);
    }
  });
  window.addEventListener("resize", updateEdges);
});

onBeforeUnmount(() => {
  if (filterTimer !== null) {
    window.clearTimeout(filterTimer);
    filterTimer = null;
  }
  stopGlide();
  chipsResize?.disconnect();
  chipsResize = null;
  window.removeEventListener("resize", updateEdges);
  window.removeEventListener("pointermove", onDragMove);
  window.removeEventListener("pointerup", onDragEnd);
  window.removeEventListener("pointercancel", onDragEnd);
});
</script>
