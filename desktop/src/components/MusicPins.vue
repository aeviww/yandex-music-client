<script setup lang="ts">
import { computed, ref } from "vue";
import { api } from "@/api/client";
import { useSection } from "@/lib/useSection";

interface Pin {
  type: string;
  data?: { id?: string | number, name?: string, seeds?: string };
}

const props = defineProps<{ kind?: "artist" | "wave", id?: string }>();
const version = ref(0);
const busy = ref(false);
const { data, loading, error } = useSection<{ pins: Pin[] }>("pins", () => String(version.value));
const pins = computed(() => (data.value?.pins ?? []).filter(pin =>
  pin.type === "artist" || (pin.type === "wave" && (!pin.data?.seeds || pin.data.seeds === "user:onyourwave"))
));
const pinned = computed(() => pins.value.some(pin =>
  pin.type === props.kind && (props.kind === "wave" || String(pin.data?.id) === props.id)
));

async function toggle() {
  if (!props.kind || busy.value) return;
  busy.value = true;
  try {
    await api.setPin(props.kind, props.id ?? "", !pinned.value);
    version.value++;
  } catch {
    error.value = true;
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <div v-if="kind">
    <button class="rounded-full bg-[var(--surface)] px-4 py-2 text-sm" :disabled="loading || busy"
      @click="error ? version++ : toggle()">
      {{ error ? "Обновить закрепления" : pinned ? "Открепить" : "Закрепить" }}
    </button>
  </div>
  <nav v-else-if="pins.length" class="mt-5 flex gap-4">
    <span class="opacity-60">Закреплено</span>
    <router-link v-for="pin in pins" :key="pin.type + pin.data?.id"
      :to="pin.type === 'wave' ? '/wave' : '/artist/' + pin.data?.id">
      {{ pin.type === 'wave' ? 'Моя волна' : pin.data?.name || pin.data?.id }}
    </router-link>
  </nav>
</template>
