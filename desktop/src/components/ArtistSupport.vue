<script setup lang="ts">
import { useSection } from "@/lib/useSection";
import { api } from "@/api/client";

interface Donation {
  data: { tipUrl: string; goal?: { title: string } };
}
const props = defineProps<{ id: string; fallback?: { title?: string; url?: string } }>();
const { data } = useSection<{ donations: Donation[] }>("donations", () => props.id);
</script>

<template>
  <button v-if="!data?.donations?.length && fallback?.url?.startsWith('https://')"
    class="my-3 flex items-center gap-2 text-[color:var(--accent)]" @click="api.openExternal(fallback.url)">
    <Icon name="ph:hand-heart" /> {{ fallback.title || "Поддержать артиста" }}
  </button>
  <template v-for="item in data?.donations" :key="item.data?.tipUrl">
    <button v-if="item.data?.tipUrl?.startsWith('https://')" class="my-3 flex items-center gap-2 text-[color:var(--accent)]"
      @click="api.openExternal(item.data.tipUrl)">
      <Icon name="ph:hand-heart" /> {{ item.data.goal?.title || 'Поддержать артиста' }}
    </button>
  </template>
</template>
