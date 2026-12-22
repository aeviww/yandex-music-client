<script setup lang="ts">
import { computed, onMounted, onUnmounted } from "vue";
import { useMusicPins, type MusicPin } from "@/stores/musicPins";
import { useTrackPins } from "@/stores/trackPins";
import { usePlayerStore } from "@/stores/player";

const props = defineProps<{ pin?: MusicPin }>();
const store = useMusicPins();
const tracks = useTrackPins();
const player = usePlayerStore();
function playWave(pin: MusicPin) {
  if (pin.kind !== "wave") return;
  const wave = pin.wave;
  void player.startWave(wave?.station ?? pin.id, wave?.name ?? pin.name, {
    seeds: wave ? [...wave.seeds] : [pin.id],
    settings: wave?.settings ?? { moodEnergy: null, diversity: null, language: null },
  });
}

function reloadPins() {
  if (!props.pin) void tracks.refresh();
}
onMounted(() => {
  if (!props.pin) window.addEventListener("focus", reloadPins);
});
onUnmounted(() => window.removeEventListener("focus", reloadPins));
const active = computed(() => !!props.pin && store.has(props.pin.id));
const label = computed(() => active.value ? "Открепить" : "Закрепить в боковой панели");
</script>

<template>
  <button v-if="pin" type="button" :aria-pressed="active" :aria-label="label" :disabled="store.busy"
    class="grid size-9 place-items-center rounded-[var(--radius-control)] hover:bg-[var(--hover)]"
    :class="active ? 'text-[color:var(--accent)]' : 'text-[color:var(--fg-dim)]'"
    @click="store.toggle(pin)">
    <Icon :name="active ? 'ph:push-pin-fill' : 'ph:push-pin'" :size="18" />
    <q-tooltip>{{ label }}</q-tooltip>
  </button>
  <section v-else-if="store.pins.length || tracks.tracks.length" class="mb-3">
    <h2 class="mx-5 mb-2 mt-3 flex items-center gap-2 text-[10px] font-semibold uppercase leading-4 tracking-[0.14em] text-[color:var(--fg-dim)]">
      Закреплено
      <span v-if="store.localOnly" title="Сохранено только на этом устройстве">
        <Icon name="ph:cloud-slash" :size="14" />
      </span>
    </h2>
    <div v-for="entry in store.pins" :key="entry.id" class="pin-row">
      <router-link class="pin-link" :title="entry.name" @click="playWave(entry)" :to="entry.kind === 'wave' ? '/wave' : '/artist/' + entry.id">
        <img v-if="entry.cover" class="size-8 rounded-full object-cover" :src="entry.cover" alt="" />
        <Icon v-else :name="entry.kind === 'wave' ? 'ph:waves' : 'ph:microphone-stage'" :size="24" />
        <span :class="entry.kind === 'wave' ? 'line-clamp-2 leading-snug' : 'truncate'">{{ entry.name }}</span>
      </router-link>
      <button :disabled="store.busy" :aria-label="'Открепить ' + entry.name" @click="store.toggle(entry)">
        <Icon name="ph:push-pin-fill" :size="14" />
      </button>
    </div>
    <div v-for="(track, index) in tracks.tracks" :key="track.id" class="pin-row">
      <button class="pin-link" @click="player.playQueue(tracks.tracks, index)">
        <img v-if="track.cover_url" class="size-8 rounded-md object-cover" :src="track.cover_url" alt="" />
        <span class="truncate">{{ track.title }}</span>
      </button>
      <button :disabled="tracks.busy" :aria-label="'Открепить ' + track.title" @click="tracks.refresh(track)">
        <Icon name="ph:push-pin-fill" :size="14" />
      </button>
    </div>
  </section>
</template>

<style scoped>
.pin-row, .pin-link { display: flex; align-items: center; gap: 10px; min-width: 0; }
.pin-row { margin: 2px 8px; padding: 5px 12px; border-radius: var(--radius-item); font-size: 13px; }
.pin-row:hover { background: var(--hover); }
.pin-link { flex: 1; }
.pin-row > button:last-child { color: var(--fg-dim); padding: 5px; }
.pin-row > button:last-child:hover { color: var(--accent); }
</style>
