<script setup lang="ts">
import { useSection } from "@/lib/useSection";

interface RelatedArtist {
  id: string;
  name: string;
  cover?: { uri?: string };
}
const props = defineProps<{ id: string }>();
const { data } = useSection<{ similarArtists: RelatedArtist[] }>("similarArtists", () => props.id);
</script>

<template>
  <section v-if="data?.similarArtists?.length" class="mt-6">
    <h2 class="text-[length:var(--section-title)] font-semibold leading-tight">Похожие артисты</h2>
    <div class="flex w-full min-w-0 flex-nowrap gap-4 overflow-x-auto py-3">
      <router-link v-for="item in data.similarArtists" :key="item.id" :to="'/artist/' + item.id"
        class="flex w-32 min-w-0 shrink-0 flex-col items-center gap-2 text-center hover:text-[color:var(--accent)]">
        <span class="portrait">
          <img v-if="item.cover?.uri" loading="lazy"
            :src="('https://' + item.cover.uri.replace(/^https?:\/\//, '')).replace('%%', '200x200')" alt="" />
          <Icon v-else name="ph:user" :size="32" />
        </span>
        <span class="line-clamp-2 w-full break-words text-[13px] font-medium leading-snug" :title="item.name">{{ item.name }}</span>
      </router-link>
    </div>
  </section>
</template>

<style scoped>
.portrait {
  display: grid;
  place-items: center;
  width: 104px;
  height: 104px;
  overflow: hidden;
  border-radius: 50%;
  background: var(--surface);
}
.portrait img { display: block; width: 100%; height: 100%; object-fit: cover; }
</style>
