<script setup lang="ts">
import type { Track } from "@/api/types";
import TrackRow from "@/components/common/TrackRow.vue";
import { usePlayerStore } from "@/stores/player/index";
import { useUiStore } from "@/stores/ui";

defineProps<{ tracks: Track[] }>();
const player = usePlayerStore();
const ui = useUiStore();
</script>

<template>
  <q-virtual-scroll :items="tracks" :virtual-scroll-item-size="ui.trackHeight" v-slot="{ item, index }">
    <TrackRow :key="item.id + '-' + index" :track="item" :index="index" @play="player.playQueue(tracks, index)" />
  </q-virtual-scroll>
</template>
