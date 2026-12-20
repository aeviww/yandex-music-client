<script setup lang="ts">
import { computed } from "vue";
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

function openClip(clip: Clip) {
  void api.openExternal("https://music.yandex.ru/clip/" + encodeURIComponent(clip.clipId));
}
</script>

<template>
  <section v-if="clips.length" class="mt-7">
    <h2 class="text-xl font-semibold">Клипы</h2>
    <div class="flex flex-nowrap gap-4 overflow-x-auto py-3">
      <button v-for="clip in clips" :key="clip.clipId" class="w-56 shrink-0 text-left" @click="openClip(clip)">
        <img v-if="poster(clip)" :src="poster(clip)" loading="lazy" class="aspect-video w-full rounded-xl object-cover" alt="" />
        <span class="mt-2 block truncate">▶ {{ clip.title }}</span>
      </button>
    </div>
  </section>
</template>
