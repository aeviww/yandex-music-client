<template>
  <q-page class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] pt-[var(--page-top-gap)] px-[var(--page-padding,40px)] pb-0 !min-h-0 !overflow-hidden">
    <div class="flex-none pb-[14px]">
      <div class="flex items-end flex-nowrap gap-[26px]">
        <div
          class="!rounded-[var(--art-radius)] rounded-[var(--radius-item)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block size-[min(23vh,var(--card-size))] !bg-[color-mix(in_srgb,var(--accent)_14%,var(--surface))] text-[color:var(--accent)]"
        >
          <Icon name="mingcute:heart-fill" :size="52" />
        </div>
        <div class="min-w-0 flex-1">
          <div
            class="text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] tracking-[0.12em] uppercase"
          >
            Плейлист
          </div>
          <div v-copyable class="text-[length:var(--page-title)] font-semibold tracking-[-0.045em] leading-[1.12] mt-1">Мне нравится</div>
          <div class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))] mt-2">
            {{ plural(tracks.length, "трек", "трека", "треков") }}
          </div>

          <div class="flex flex-wrap items-center mt-4 gap-[10px]">
            <div class="inline-flex h-8 items-center justify-center px-4 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none" @click="playFrom(0)">
              <Icon name="mingcute:play-fill" :size="15" />
              <span>Слушать</span>
            </div>
            <div class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none" @click="shufflePlay">
              <Icon name="mingcute:shuffle-line" :size="15" />
              <span>Перемешать</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div v-if="loading" class="flex items-center justify-center flex-auto">
      <q-spinner size="24px" color="primary" />
    </div>

    <div v-else class="flex flex-auto flex-col min-h-0 overflow-hidden overscroll-contain">
      <div class="flex-none flex items-center gap-[14px] h-[32px] px-[12px] py-0 text-[10px] font-medium tracking-[0.12em] uppercase text-[color:var(--fg-dim)] border-0 border-b border-solid border-[var(--line)]">
        <div class="w-[20px] text-center">#</div>
        <div class="w-[34px]" />
        <div class="min-w-0 flex-1">Название</div>
        <div class="max-[1023px]:hidden w-[clamp(100px,14vw,190px)]">Альбом</div>
        <div class="w-[40px] text-right">Время</div>
      </div>

      <q-virtual-scroll
        v-if="tracks.length"
        v-slot="{ item, index }"
        class="flex-auto min-h-0 overflow-x-hidden overflow-y-auto pb-[18px] overscroll-contain [&_.q-virtual-scroll__content]:min-w-0"
        :items="tracks"
        :virtual-scroll-item-size="ui.trackHeight"
        :virtual-scroll-slice-size="20"
      >
        <TrackRow
          :key="`${item.id}-${index}`"
          :track="item"
          :index="index"
          @play="playFrom(index)"
        />
      </q-virtual-scroll>

      <div v-else class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))] py-10">Здесь пока ничего нет</div>
    </div>
  </q-page>
</template>

<script setup lang="ts">
import { onMounted, ref } from "vue";
import TrackRow from "@/components/common/TrackRow.vue";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import { plural } from "@/lib/format";
import { readCache, swr } from "@/lib/cache";
import { vCopyable } from "@/lib/copyable";
import { usePlayerStore } from "@/stores/player/index";
import { useUiStore } from "@/stores/ui";

const ui = useUiStore();
const player = usePlayerStore();
const tracks = ref<Track[]>([]);
const loading = ref(false);

function playFrom(i: number) {
  if (tracks.value.length) void player.playQueue(tracks.value, i);
}

function shufflePlay() {
  if (!tracks.value.length) return;
  const start = Math.floor(Math.random() * tracks.value.length);
  void player.playQueue(tracks.value, start).then(() => {
    if (!player.shuffle) player.toggleShuffle();
  });
}

onMounted(() => {
  tracks.value = readCache<Track[]>("liked.tracks") ?? [];
  loading.value = !tracks.value.length;

  void swr<Track[]>("liked.tracks", () => api.likedTracks(), {
    onData: (data) => {
      tracks.value = data;
    },
    onSettled: () => {
      loading.value = false;
    },
  });
});
</script>
