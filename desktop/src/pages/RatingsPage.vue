<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { useSection } from "@/lib/useSection";
import { cachedAvatar, fetchAvatars } from "@/lib/artistAvatar";
import { vCopyable } from "@/lib/copyable";
import { useLibraryStore } from "@/stores/library";

interface Entity {
  id: string | number;
  name?: string;
  title?: string;
  cover_url?: string | null;
  artist?: string;
  year?: number | null;
}
interface Item {
  id: string;
  name: string;
  cover_url: string | null;
  subtitle?: string;
}

const props = defineProps<{ kind: string }>();
const router = useRouter();
const library = useLibraryStore();
const albums = computed(() => props.kind === "albums");
const section = () => (albums.value ? "likedAlbums" : "likedArtists");
const { data, loading, error } = useSection<Entity[]>(section, () => props.kind);
const avatars = ref<Record<string, string | null>>({});

const items = computed<Item[]>(() => {
  const unique = new Map<string, Item>();
  if (albums.value) {
    for (const album of library.sortedLikedAlbums) {
      unique.set(album.id, {
        id: album.id,
        name: album.title,
        cover_url: album.cover_url,
        subtitle: album.artists,
      });
    }
  }
  if (Array.isArray(data.value)) {
    for (const entry of data.value) {
      const id = entry?.id != null ? String(entry.id) : "";
      if (!id) continue;
      const existing = unique.get(id);
      const name = (entry.title || entry.name || existing?.name || "").trim();
      if (!name) continue;
      unique.set(id, {
        id,
        name,
        cover_url: entry.cover_url || existing?.cover_url || null,
        subtitle: entry.artist || existing?.subtitle || undefined,
      });
    }
  }
  return [...unique.values()];
});

function coverOf(item: Item): string | null {
  return item.cover_url || (albums.value ? null : avatars.value[item.id] || null);
}

watch([() => props.kind, data], async () => {
  if (albums.value) return;
  const entries = Array.isArray(data.value) ? data.value : [];
  const missing = entries
    .filter((entry) => entry.id != null && !entry.cover_url)
    .map((entry) => String(entry.id));
  if (!missing.length) return;
  const next = { ...avatars.value };
  const pending: string[] = [];
  for (const id of missing) {
    const cached = cachedAvatar(id);
    if (cached) next[id] = cached;
    else pending.push(id);
  }
  avatars.value = next;
  for (let i = 0; i < pending.length; i += 12) {
    const loaded = await fetchAvatars(pending.slice(i, i + 12));
    avatars.value = { ...avatars.value, ...loaded };
  }
}, { immediate: true });
</script>

<template>
  <q-page class="p-[var(--page-padding)]">
    <h1 class="mb-5 text-2xl font-semibold">Мне нравится · {{ albums ? 'Альбомы' : 'Артисты' }}</h1>
    <q-spinner v-if="loading && !items.length" />
    <p v-else-if="!error && !items.length" class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]">Здесь пока пусто</p>
    <div
      v-if="items.length"
      class="grid max-h-[65vh] grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)] overflow-y-auto p-1"
    >
      <div v-for="item in items" :key="item.id" class="flex-none">
        <div
          class="rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] ease-[ease] hover:bg-[var(--surface)] w-full min-w-0"
          @click="router.push((albums ? '/album/' : '/artist/') + item.id)"
        >
          <div
            :class="[
              albums ? '!rounded-[var(--art-radius)] rounded-[var(--radius-item)]' : 'rounded-full',
              'overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block w-[100%] aspect-square',
            ]"
          >
            <img
              v-if="coverOf(item)"
              loading="lazy"
              decoding="async"
              :src="coverOf(item) ?? undefined"
            />
            <Icon v-else :name="albums ? 'ph:images' : 'ph:users-three'" :size="26" class="text-[color:var(--fg-faint)]" />
          </div>
          <div
            v-copyable
            class="text-[calc(13px*var(--text-scale,1))] font-medium truncate mt-2"
            :class="{ 'text-center': !albums }"
          >
            {{ item.name }}
          </div>
          <div v-if="albums && item.subtitle" class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">
            {{ item.subtitle }}
          </div>
        </div>
      </div>
    </div>
  </q-page>
</template>
