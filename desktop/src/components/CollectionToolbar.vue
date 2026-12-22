<script setup lang="ts">
import { ref } from "vue";
import DeviceQueues from "@/components/DeviceQueues.vue";
import { syncQueue } from "@/lib/syncSettings";

defineProps<{ playlists: number; albums: number }>();
defineEmits<{ create: [] }>();
const view = defineModel<"playlists" | "albums">("view", { required: true });
const filter = defineModel<string>("filter", { required: true });
const menuOpen = ref(false);
const tabs = [
  { key: "playlists", title: "Плейлисты", icon: "ph:playlist" },
  { key: "albums", title: "Альбомы", icon: "ph:vinyl-record" },
] as const;
const ratings = [
  { name: "Мне нравится", icon: "ph:heart", paths: ["/liked", "/favorites/albums", "/favorites/artists"] },
  { name: "Не нравится", icon: "ph:heart-break", paths: ["/disliked/tracks", "/disliked/albums", "/disliked/artists"] },
];

function select(key: typeof view.value) {
  if (view.value === key) return;
  view.value = key;
  filter.value = "";
}
</script>

<template>
  <header class="collection">
    <div class="heading">
      <h1>Коллекция</h1>
      <DeviceQueues v-if="syncQueue" />
      <button class="create" aria-label="Новый плейлист" @click="$emit('create')">
        <Icon name="ph:plus-bold" :size="15" />
        <span>Новый плейлист</span>
      </button>
    </div>
    <div class="toolbar">
      <nav aria-label="Раздел коллекции">
        <button v-for="tab in tabs" :key="tab.key" class="tab" :aria-pressed="view === tab.key" @click="select(tab.key)">
          <Icon :name="tab.icon" :size="18" />
          {{ tab.title }}
          <span>{{ tab.key === "albums" ? albums : playlists }}</span>
        </button>
        <button class="ratings" aria-haspopup="menu" :aria-expanded="menuOpen">
          Оценки <Icon name="ph:caret-down" :size="13" />
          <q-menu v-model="menuOpen" :offset="[0, 6]" class="!rounded-[var(--radius-card)] !bg-[var(--surface-2)] p-2">
            <div class="rating-menu">
              <section v-for="group in ratings" :key="group.name">
                <h3><Icon :name="group.icon" :size="16" />{{ group.name }}</h3>
                <router-link v-for="(path, i) in group.paths" :key="path" v-close-popup :to="path">
                  {{ ["Треки", "Альбомы", "Артисты"][i] }}
                </router-link>
              </section>
            </div>
          </q-menu>
        </button>
      </nav>
      <label class="search">
        <Icon name="ph:magnifying-glass" :size="16" />
        <input v-model="filter" type="search" aria-label="Поиск в коллекции"
          :placeholder="view === 'albums' ? 'Найти альбом' : 'Найти плейлист'" />
      </label>
    </div>
  </header>
</template>

<style scoped>
.collection { container-type: inline-size; }
.heading, .toolbar, nav, button, .search, h3 { display: flex; align-items: center; }
.heading, button, .search, h3 { gap: 8px; }
h1 { margin: 0 auto 0 0; font-size: var(--page-title); line-height: 1.2; font-weight: 650; letter-spacing: -.035em; }
button {
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--fg-dim);
  font: 500 calc(13px * var(--text-scale, 1))/1 var(--app-font);
  cursor: pointer;
  transition: color .15s, background .15s;
}
button:hover, button[aria-expanded=true], button[aria-pressed=true] { color: var(--fg); }
.create {
  height: 36px;
  padding: 0 16px;
  border-radius: var(--radius-control);
  background: var(--accent);
  color: var(--on-accent);
  font-weight: 600;
}
.create:hover { background: color-mix(in srgb, var(--accent) 88%, white); color: var(--on-accent); }
.toolbar { margin-top: 18px; gap: 16px; border-bottom: 1px solid var(--line); }
nav { gap: 24px; }
.tab, .ratings { height: 52px; position: relative; }
.tab span { font-size: 12px; color: var(--fg-dim); font-variant-numeric: tabular-nums; }
.tab[aria-pressed=true]::after {
  content: ""; position: absolute; inset: auto 0 -1px; height: 2px;
  border-radius: 2px; background: var(--accent);
}
.tab[aria-pressed=true] :deep(svg), .tab[aria-pressed=true] span { color: var(--accent); }
.ratings[aria-expanded=true] :deep(svg) { transform: rotate(180deg); }
.search {
  margin-left: auto; width: clamp(180px, 28%, 290px); height: 34px; padding: 0 12px;
  background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-control); color: var(--fg-dim);
}
.search:focus-within { border-color: var(--accent); }
.search input {
  flex: 1; min-width: 0; padding: 0; color: var(--fg); font-size: 13px;
  background: none; border: 0; outline: none;
}
.search input::placeholder { color: var(--fg-dim); }
.rating-menu { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.rating-menu section { min-width: 140px; }
h3 { margin: 0; padding: 8px 10px; font-size: 12px; font-weight: 500; line-height: 1.4; color: var(--fg-dim); }
.rating-menu a { display: block; padding: 8px 10px; font-size: 13px; color: var(--fg); border-radius: var(--radius-control); }
.rating-menu a:hover { background: var(--hover); }
@container (max-width: 610px) {
  .toolbar { flex-direction: column; align-items: stretch; gap: 12px; margin-top: 8px; border: 0; }
  nav { border-bottom: 1px solid var(--line); gap: 16px; }
  .search { width: 100%; }
  .ratings { margin-left: auto; }
}
@container (max-width: 420px) {
  .create span, .tab span, .tab :deep(svg) { display: none; }
  .create { width: 36px; padding: 0; justify-content: center; }
}
</style>
