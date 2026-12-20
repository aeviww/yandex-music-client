<template>
  <Transition enter-active-class="transition duration-300 ease-out" leave-active-class="transition duration-200 ease-in" enter-from-class="opacity-0 scale-[0.99]" leave-to-class="opacity-0">
    <div
      v-if="player.fullscreen && player.current"
      class="fixed inset-0 z-[2600] flex flex-col overflow-hidden isolate bg-[#080808] text-[color:#fff]"
    >
      <img
        v-if="coverUrl"
        class="absolute inset-[-12%] opacity-[0.55] w-[124%] h-[124%] object-cover [filter:blur(70px)_saturate(150%)] [transform:scale(1.1)]"
        :src="coverUrl" alt=""
      />
      <div class="absolute inset-0 [background:radial-gradient(circle_at_50%_20%,rgba(0,0,0,0.15),rgba(0,0,0,0.8)),rgba(8,8,8,0.45)]" />

      <div class="relative z-[4] flex items-center justify-end gap-[12px] px-[14px] py-[10px]">
        <div class="self-stretch flex-1 min-h-[36px] [-webkit-app-region:drag]" @mousedown="onDrag" @dblclick="toggleNative" />
        <div class="flex items-center gap-[6px]">
          <button class="flex w-[30px] h-[30px] items-center justify-center rounded-[calc(var(--radius)*3)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none" @click="openLyrics">
            <Icon name="ph:microphone-stage" :size="18" />
            <q-tooltip>Текст трека</q-tooltip>
          </button>
          <button
            class="flex w-[30px] h-[30px] items-center justify-center rounded-[calc(var(--radius)*3)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none"
            :class="{ 'text-[color:var(--accent)]': showQueue }"
            @click="showQueue = !showQueue"
          >
            <Icon name="ph:playlist" :size="18" />
            <q-tooltip>Очередь</q-tooltip>
          </button>
          <button class="flex w-[30px] h-[30px] items-center justify-center rounded-[calc(var(--radius)*3)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none" @click="toggleNative">
            <Icon
              :name="native ? 'ph:copy' : 'ph:square'"
              :size="16"
            />
            <q-tooltip>
              {{ native ? "Оконный режим" : "Весь экран" }}
            </q-tooltip>
          </button>
          <button class="flex w-[30px] h-[30px] items-center justify-center rounded-[calc(var(--radius)*3)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none" @click="close">
            <Icon name="ph:x" :size="19" />
            <q-tooltip>Закрыть (Esc)</q-tooltip>
          </button>
        </div>
      </div>

      <div class="relative z-[2] flex min-h-0 flex-1">
        <div
          class="flex min-w-0 flex-1 flex-col items-center justify-center gap-[22px] pt-[10px] px-[32px] pb-[44px] transition-[padding] duration-[260ms] ease-[cubic-bezier(0.22,0.65,0.28,1)]"
          :class="{ 'pr-[380px] max-[1000px]:pr-[32px]': showQueue }"
        >
          <div class="!rounded-[var(--art-radius)] group relative flex w-[min(52vh,460px)] h-[min(52vh,460px)] items-center justify-center overflow-hidden rounded-[calc(var(--radius)*1.5)] bg-[rgba(255,255,255,0.05)] shadow-[0_30px_80px_rgba(0,0,0,0.55)] [&_img]:w-full [&_img]:h-full [&_img]:cursor-pointer [&_img]:object-cover">
            <Transition enter-active-class="transition duration-300 ease-out" leave-active-class="transition duration-200 ease-in" enter-from-class="opacity-0 scale-[0.99]" leave-to-class="opacity-0">
              <video v-if="videoUrl" :key="videoUrl" :src="videoUrl" :poster="coverUrl"
                class="h-full w-full object-cover" autoplay muted loop playsinline
                @error="failedVideo = videoUrl" @click="openLyrics" />
              <img
                v-else-if="coverUrl"
                :key="coverUrl"
                :src="coverUrl"
                decoding="async"
                alt=""
                @click="openLyrics"
              />
              <Icon
                v-else
                name="ph:music-note"
                :size="72"
                class="text-[color:var(--fg-faint)]"
              />
            </Transition>

            <div class="absolute inset-0 flex flex-col items-center justify-center gap-[14px] bg-[rgba(0,0,0,0.5)] opacity-0 transition-opacity duration-[160ms] ease-[ease] group-hover:opacity-100">
              <div class="flex items-center gap-[14px]">
                <button
                  class="flex w-[44px] h-[44px] items-center justify-center border-0 rounded-[calc(var(--radius)*3)] bg-[rgba(255,255,255,0.12)] text-[color:#fff] cursor-pointer transition-[background,transform] duration-[140ms] ease-[ease] hover:bg-[rgba(255,255,255,0.22)] hover:scale-105 disabled:cursor-default disabled:opacity-35"
                  :disabled="!player.hasPrev"
                  @click.stop="player.prev()"
                >
                  <Icon name="ph:skip-back-fill" :size="22" />
                  <q-tooltip>Предыдущий</q-tooltip>
                </button>
                <button
                  class="flex w-[62px] h-[62px] items-center justify-center border-0 rounded-[calc(var(--radius)*3)] bg-[#fff] text-[color:#111] cursor-pointer transition-[background,transform] duration-[140ms] ease-[ease] hover:bg-[#fff] hover:scale-105 disabled:cursor-default disabled:opacity-35"
                  @click.stop="player.toggle()"
                >
                  <Icon
                    :name="
                      player.isPlaying
                        ? 'ph:pause-fill'
                        : 'ph:play-fill'
                    "
                    :size="28"
                  />
                  <q-tooltip>
                    {{ player.isPlaying ? "Пауза" : "Играть" }}
                  </q-tooltip>
                </button>
                <button
                  class="flex w-[44px] h-[44px] items-center justify-center border-0 rounded-[calc(var(--radius)*3)] bg-[rgba(255,255,255,0.12)] text-[color:#fff] cursor-pointer transition-[background,transform] duration-[140ms] ease-[ease] hover:bg-[rgba(255,255,255,0.22)] hover:scale-105 disabled:cursor-default disabled:opacity-35"
                  :disabled="!player.hasNext"
                  @click.stop="player.next()"
                >
                  <Icon name="ph:skip-forward-fill" :size="22" />
                  <q-tooltip>Следующий</q-tooltip>
                </button>
              </div>
              <div class="flex items-center gap-[14px] [&>button]:w-[36px] [&>button]:h-[36px]">
                <button
                  class="flex w-[44px] h-[44px] items-center justify-center border-0 rounded-[calc(var(--radius)*3)] bg-[rgba(255,255,255,0.12)] text-[color:#fff] cursor-pointer transition-[background,transform] duration-[140ms] ease-[ease] hover:bg-[rgba(255,255,255,0.22)] hover:scale-105 disabled:cursor-default disabled:opacity-35"
                  :class="{ 'text-[color:var(--accent)]': liked }"
                  @click.stop="like"
                >
                  <Icon
                    :name="
                      liked ? 'ph:heart-fill' : 'ph:heart'
                    "
                    :size="19"
                  />
                  <q-tooltip>
                    {{ liked ? "Убрать лайк" : "Мне нравится" }}
                  </q-tooltip>
                </button>
                <button
                  class="flex w-[44px] h-[44px] items-center justify-center border-0 rounded-[calc(var(--radius)*3)] bg-[rgba(255,255,255,0.12)] text-[color:#fff] cursor-pointer transition-[background,transform] duration-[140ms] ease-[ease] hover:bg-[rgba(255,255,255,0.22)] hover:scale-105 disabled:cursor-default disabled:opacity-35"
                  :class="{ 'text-[color:var(--accent)]': showQueue }"
                  @click.stop="showQueue = !showQueue"
                >
                  <Icon name="ph:playlist" :size="19" />
                  <q-tooltip>Очередь</q-tooltip>
                </button>
                <button ref="dotsButton" class="flex w-[44px] h-[44px] items-center justify-center border-0 rounded-[calc(var(--radius)*3)] bg-[rgba(255,255,255,0.12)] text-[color:#fff] cursor-pointer transition-[background,transform] duration-[140ms] ease-[ease] hover:bg-[rgba(255,255,255,0.22)] hover:scale-105 disabled:cursor-default disabled:opacity-35" @click.stop>
                  <Icon name="ph:dots-three-vertical-bold" :size="19" />
                  <TrackMenu :track="player.current" />
                </button>
              </div>
            </div>
          </div>

          <Transition enter-active-class="transition duration-300 ease-out" leave-active-class="transition duration-200 ease-in" enter-from-class="opacity-0 scale-[0.99]" leave-to-class="opacity-0" mode="out-in">
            <div :key="player.current.id" class="max-w-[min(90vw,620px)] text-center">
              <div class="truncate text-[26px] font-[650] tracking-[-0.01em]"><TrackTitle :track="player.current" /></div>
              <div class="truncate mt-[6px] text-[14px] text-[color:rgba(255,255,255,0.62)]">
                <ArtistsLine :artists="player.current.artists" :limit="3" />
              </div>
            </div>
          </Transition>

          <div class="flex w-[min(80vw,560px)] items-center gap-[10px] [&_.q-slider]:flex-1">
            <span class="text-[calc(11px*var(--text-scale,1))] text-[color:var(--fg-faint)]">{{
              formatDuration(seekValue * 1000)
            }}</span>
            <q-slider
              dense
              color="red"
              :model-value="seekValue"
              :min="0"
              :max="Math.max(player.duration, 1)"
              :step="1"
              @update:model-value="onSeekInput"
              @change="onSeekCommit"
            />
            <span class="text-[calc(11px*var(--text-scale,1))] text-[color:var(--fg-faint)]">{{
              formatDuration(player.duration * 1000)
            }}</span>
          </div>
        </div>

        <Transition enter-active-class="transition duration-300 ease-out" leave-active-class="transition duration-200 ease-in" enter-from-class="opacity-0 scale-[0.99]" leave-to-class="opacity-0">
          <div v-if="showQueue" class="absolute top-[4px] right-[16px] bottom-[18px] z-[3] flex w-[344px] flex-col overflow-hidden border border-[color:rgba(255,255,255,0.07)] rounded-[calc(var(--radius)*1.6667)] [background:linear-gradient(180deg,rgba(24,24,28,0.58),rgba(10,10,12,0.78))] shadow-[0_30px_70px_rgba(0,0,0,0.5),inset_0_1px_0_rgba(255,255,255,0.05)] backdrop-blur-[34px] backdrop-saturate-[160%]">
            <div class="flex items-center justify-between pt-[14px] pr-[10px] pb-[12px] pl-[18px] text-[11px] font-semibold tracking-[0.09em] uppercase text-[color:rgba(255,255,255,0.5)]">
              <span class="flex-1">Очередь</span>
              <SaveQueueButton />
              <button class="flex w-[30px] h-[30px] items-center justify-center rounded-[calc(var(--radius)*3)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none" @click="showQueue = false">
                <Icon name="ph:x" :size="16" />
              </button>
            </div>
            <q-scroll-area class="flex-1 min-h-0 pt-0 px-[8px] pb-[10px]">
              <div
                v-for="item in queueWindow"
                :key="`${item.index}-${item.track.id}`"
                class="flex items-center gap-[10px] px-[10px] py-[7px] rounded-[var(--radius)] cursor-pointer transition-[background,color] duration-[140ms] ease-[ease] hover:bg-[rgba(255,255,255,0.07)]"
                :class="{ 'bg-[rgba(255,255,255,0.1)] text-[color:var(--accent)]': item.index === player.index }"
                @click="jumpTo(item.index)"
              >
                <div class="!rounded-[var(--art-radius)] w-[34px] h-[34px] flex-none overflow-hidden rounded-[calc(var(--radius)*0.6667)] bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block">
                  <img
                    v-if="item.track.cover_url"
                    :src="item.track.cover_url"
                    loading="lazy"
                    decoding="async"
                    alt=""
                  />
                  <Icon
                    v-else
                    name="ph:music-note"
                    :size="14"
                    class="text-[color:var(--fg-faint)]"
                  />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="truncate text-[calc(13px*var(--text-scale,1))]"><TrackTitle :track="item.track" /></div>
                  <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">
                    <ArtistsLine :artists="item.track.artists" :limit="2" />
                  </div>
                </div>
                <Icon
                  v-if="item.index === player.index"
                  :name="
                    player.isPlaying
                      ? 'ph:pause-fill'
                      : 'ph:play-fill'
                  "
                  :size="13"
                />
                <TrackMenu :context-menu="true" :track="item.track" />
              </div>
              <div v-if="!queueWindow.length" class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))] p-4">
                Очередь пуста
              </div>
            </q-scroll-area>
          </div>
        </Transition>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
import { animatedArtwork } from "@/lib/motion";
import SaveQueueButton from "@/components/player/SaveQueueButton.vue";
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute } from "vue-router";
import ArtistsLine from "@/components/common/ArtistsLine.vue";
import TrackMenu from "@/components/common/TrackMenu.vue";
import TrackTitle from "@/components/common/TrackTitle.vue";
import { formatDuration } from "@/lib/format";
import {
  isNativeFullscreen,
  setNativeFullscreen,
  startWindowDrag,
} from "@/lib/window";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";

const player = usePlayerStore();
const library = useLibraryStore();
const route = useRoute();

const showQueue = ref(false);
const native = ref(false);
const dotsButton = ref<HTMLElement | null>(null);

const failedVideo = ref("");
const videoUrl = computed(() => {
  const uri = player.current?.video_url;
  if (!animatedArtwork.value || !uri || !player.isPlaying || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return "";
  const url = uri.startsWith("https://") ? uri : "https://" + uri.replace(/^\/\//, "");
  return url === failedVideo.value ? "" : url;
});

const coverUrl = computed(() => {
  const track = player.current;
  const url = track?.cover_url_large || track?.cover_url || "";
  return url.replace(/\/\d+x\d+(?=$|\?)/, "/1000x1000");
});

const scrubbing = ref<number | null>(null);
const seekValue = computed(() => scrubbing.value ?? player.progress);

function onSeekInput(value: number | null) {
  scrubbing.value = Number(value ?? 0);
}

function onSeekCommit(value: number | null) {
  const target = Number(value ?? 0);
  scrubbing.value = null;
  player.seek(target);
}
const liked = computed(() =>
  player.current ? library.liked(player.current.id) : false,
);

const HISTORY = 5;
const VISIBLE = 60;

const queueWindow = computed(() => {
  const queue = player.queue ?? [];
  const start = Math.max(0, player.index - HISTORY);
  const end = Math.min(queue.length, player.index + 1 + VISIBLE);
  const out: Array<{ track: (typeof queue)[number]; index: number }> = [];
  for (let i = start; i < end; i++) {
    const track = queue[i];
    if (track) out.push({ track, index: i });
  }
  return out;
});

function jumpTo(index: number) {
  player.index = index;
  void player.loadCurrent();
}

function onDrag(event: MouseEvent) {
  if (event.button !== 0 || native.value) return;
  void startWindowDrag(event);
}

function like() {
  if (player.current) void library.toggleLike(player.current);
}

function openLyrics() {
  void player.openLyricsFullscreen();
}

async function toggleNative() {
  const value = !native.value;
  const ok = await setNativeFullscreen(value);
  native.value = ok ? value : await isNativeFullscreen();
}

function close() {
  const wasNative = native.value;
  showQueue.value = false;
  player.closeFullscreen();
  if (!wasNative) return;
  native.value = false;
  window.setTimeout(() => {
    void setNativeFullscreen(false);
  }, 340);
}

function onKey(event: KeyboardEvent) {
  if (!player.fullscreen) return;
  if (event.key === "Escape") close();
}

watch(
  () => player.fullscreen,
  (open) => {
    if (open) {
      void isNativeFullscreen().then((value) => {
        native.value = value;
      });
      return;
    }
    showQueue.value = false;
    if (native.value) {
      native.value = false;
      void setNativeFullscreen(false);
    }
  },
);

watch(
  () => route.fullPath,
  () => {
    if (player.fullscreen) close();
  },
);

onMounted(() => {
  window.addEventListener("keydown", onKey);
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKey);
});
</script>
