<template>
  <div class="flex flex-col gap-4 h-[calc(100vh_-_52px_-_var(--player-height,_78px))] px-[var(--page-padding,40px)] pt-[var(--page-top-gap)]">
    <div class="flex items-center gap-3">
      <h1 class="text-3xl font-semibold m-0 flex-1">Музыка на компьютере</h1>
      <button :disabled="local.busy" :class="BUTTON" @click="local.update('add')">Добавить папку</button>
      <button :disabled="local.busy || !local.folders.length" :class="BUTTON" @click="local.update('scan')">Обновить</button>
    </div>
    <div class="overflow-auto max-h-32 text-[var(--fg-dim)]">
      <p v-if="!local.folders.length && !local.busy">Выбери папку с музыкой. Mashiro найдёт треки во вложенных папках и запомнит их для прослушивания без сети.</p>
      <div v-for="path in local.folders" :key="path" class="flex items-center gap-3 py-1">
        <Icon name="mingcute:folder-line" />
        <span class="truncate flex-1" :title="path">{{ path }}</span>
        <button :disabled="local.busy" title="Файлы останутся на диске" @click="local.update('remove', path)">Убрать из медиатеки</button>
      </div>
    </div>
    <div v-if="local.busy || local.message" role="status">{{ local.busy ? 'Читаю медиатеку…' : local.message }}</div>
    <div class="flex items-center gap-4">
      <input v-model="query" placeholder="Трек, исполнитель или альбом" class="flex-1 rounded-xl bg-[var(--surface)] px-4 py-2" />
      <span class="text-[var(--fg-faint)]">Треков — {{ tracks.length }}</span>
      <button v-if="tracks.length" :class="BUTTON" @click="player.playQueue(tracks)">Слушать</button>
    </div>
    <q-virtual-scroll class="flex-1 min-h-0 overflow-auto" :items="tracks" :virtual-scroll-item-size="56">
      <template #default="{ item, index }">
        <div :key="item.id" class="flex items-center gap-4 px-3 h-14 rounded-lg hover:bg-[var(--hover)]"
          :class="{ 'text-[var(--accent)]': player.current?.id === item.id }">
          <button class="flex items-center gap-3 flex-1 min-w-0 text-left" @click="player.playQueue(tracks, index)">
            <Icon name="mingcute:play-fill" :size="16" />
            <span class="flex-1 min-w-0">
              <span class="block truncate">{{ item.title }}</span>
              <span class="block text-xs truncate text-[var(--fg-dim)]">{{ artistNames(item.artists) || 'Без исполнителя' }}</span>
            </span>
          </button>
          <span class="w-1/4 truncate text-[var(--fg-dim)]">{{ item.album_title }}</span>
          <span class="tabular-nums text-xs">{{ formatDuration(item.duration_ms) }}</span>
          <button title="Играть следующим" aria-label="Играть следующим" @click="player.playNext(item)"><Icon name="mingcute:add-circle-line" /></button>
        </div>
      </template>
    </q-virtual-scroll>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, onMounted } from "vue";
import { useLocalMusic } from "@/stores/localMusic";
import { usePlayerStore } from "@/stores/player/index";
import { matchTracks } from "@/lib/quickSearch";
import { artistNames, formatDuration } from "@/lib/format";
import { BUTTON } from "@/components/settings/classes";

const local = useLocalMusic();
const player = usePlayerStore();
const query = ref("");
const tracks = computed(() => query.value.trim() ? matchTracks(local.tracks, query.value) : local.tracks);
onMounted(() => local.update());
</script>
