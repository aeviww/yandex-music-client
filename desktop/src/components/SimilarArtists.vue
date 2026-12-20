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
    <h2 class="text-xl font-semibold">Похожие артисты</h2>
    <div class="flex flex-nowrap gap-4 overflow-x-auto py-3">
      <router-link v-for="item in data.similarArtists" :key="item.id" :to="'/artist/' + item.id"
        class="w-32 shrink-0 truncate text-center hover:text-[color:var(--accent)]">
        <img v-if="item.cover?.uri" class="mx-auto mb-2 size-24 rounded-full object-cover" loading="lazy"
          :src="'https://' + item.cover.uri.replace('%%', '200x200')" alt="" />
        {{ item.name }}
      </router-link>
    </div>
  </section>
</template>
