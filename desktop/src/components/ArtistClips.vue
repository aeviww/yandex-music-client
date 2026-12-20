<script setup lang="ts">
import { usePlayerStore } from "@/stores/player/index";
import { computed, ref, watch } from "vue";
import { useSection } from "@/lib/useSection";
import { api } from "@/api/client";

interface Clip {
  clipId: string;
  title: string;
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

function play(clip: Clip) {
  if (clip.previewUrl?.startsWith("https://")) selected.value = clip;
  else openClip(clip);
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
        <video class="max-h-[70vh] w-full" :src="selected.previewUrl" controls autoplay
          @play="player.isPlaying && player.toggle()" />
        <div class="mt-3 flex items-center justify-between">
          <span>{{ selected.title }} · Превью</span>
          <button @click="openClip(selected)">Открыть клип в Яндекс Музыке</button>
          <button v-close-popup>Закрыть</button>
        </div>
      </div>
    </q-dialog>
  </section>
</template>
