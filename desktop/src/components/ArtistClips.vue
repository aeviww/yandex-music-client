<script setup lang="ts">
import { usePlayerStore } from "@/stores/player/index";
import { computed, ref, watch } from "vue";
import { useSection } from "@/lib/useSection";
import { api } from "@/api/client";

interface Clip {
  clipId: string;
  title: string;
  playerId?: string;
  previewUrl?: string;
  thumbnail?: string;
  cover?: { uri?: string };
}

const props = defineProps<{ id: string }>();
const { data } = useSection<{ items: { data: { clip: Clip } }[] }>("clips", () => props.id);
const clips = computed(() => data.value?.items?.map(item => item.data?.clip).filter(Boolean) ?? []);

function poster(clip: Clip) {
  const uri = clip.cover?.uri || clip.thumbnail;
  if (typeof uri !== "string") return;
  return (uri.startsWith("https://") ? uri : "https://" + uri).replace("%%", "400x400");
}

const player = usePlayerStore();
const selected = ref<Clip>();
watch(() => props.id, () => { selected.value = undefined; });

const full = ref(false);
const embed = computed(() => {
  const id = selected.value?.playerId;
  return id && /^[a-zA-Z0-9_-]+$/.test(id)
    ? "https://frontend.vh.yandex.ru/player/" + id : "";
});
const preview = computed(() => {
  const url = selected.value?.previewUrl;
  return url?.startsWith("https://") ? url : "";
});

function play(clip: Clip) {
  selected.value = clip;
  full.value = !preview.value && !!embed.value;
  if (!full.value && !preview.value) {
    selected.value = undefined;
    openClip(clip);
  } else if (player.isPlaying) {
    void player.toggle();
  }
}

function openClip(clip: Clip) {
  void api.openExternal("https://music.yandex.ru/clip/" + encodeURIComponent(clip.clipId));
}
</script>

<template>
  <section v-if="clips.length" class="mt-7">
    <h2 class="text-xl font-semibold">Клипы</h2>
    <div class="flex flex-nowrap gap-4 overflow-x-auto py-3">
      <button v-for="clip in clips" :key="clip.clipId" class="w-56 shrink-0 text-left" @click="play(clip)">
        <img v-if="poster(clip)" :src="poster(clip)" loading="lazy" class="aspect-video w-full rounded-xl object-cover" alt="" />
        <span class="mt-2 block truncate">▶ {{ clip.title }}</span>
      </button>
    </div>
    <q-dialog :model-value="!!selected" @hide="selected = undefined">
      <div v-if="selected" class="w-[900px] !max-w-[90vw] rounded-xl bg-[var(--surface)] p-4">
        <iframe v-if="full" :src="embed" :title="selected.title"
          class="aspect-video max-h-[70vh] w-full border-0" allowfullscreen
          sandbox="allow-scripts allow-same-origin allow-presentation"
          allow="autoplay; fullscreen; encrypted-media; picture-in-picture" />
        <video v-else class="max-h-[70vh] w-full" :src="preview" controls autoplay
          @play="player.isPlaying && player.toggle()" />
        <div class="mt-3 flex items-center justify-between">
          <span>{{ selected.title }}{{ full ? "" : " · Превью" }}</span>
          <button v-if="embed && preview" class="text-[color:var(--accent)]" @click="full = !full">
            {{ full ? "Вернуться к превью" : "Плеер Яндекса" }}
          </button>
          <button @click="openClip(selected)">Открыть клип в Яндекс Музыке</button>
          <button v-close-popup>Закрыть</button>
        </div>
      </div>
    </q-dialog>
  </section>
</template>
