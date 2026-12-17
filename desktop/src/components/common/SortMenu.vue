<template>
  <button
    type="button"
    class="inline-flex h-8 min-w-0 items-center gap-2 rounded-[var(--radius-control)] border-0 bg-transparent px-2.5 text-[13px] text-[color:var(--fg-dim)] transition-colors duration-200 hover:bg-[var(--surface)] hover:text-[color:var(--fg)] aria-expanded:bg-[var(--surface)]"
    :aria-expanded="open"
    aria-haspopup="menu"
    :aria-label="'Сортировка: ' + label"
    title="Сортировка"
  >
    <svg class="shrink-0" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M2 4h7M2 8h5M2 12h3" />
      <path class="origin-[12px_8px] transition-transform duration-200" :class="{ 'rotate-180': direction === 'asc' }" d="M12 3v10m-3-3 3 3 3-3" />
    </svg>
    <span class="truncate">{{ label }}</span>
    <Icon name="mingcute:down-line" :size="13" class="shrink-0 transition-transform duration-200" :class="{ 'rotate-180': open }" />
    <q-menu v-model="open" anchor="bottom right" self="top right" :offset="[0, 6]" transition-show="fade" transition-hide="fade" :transition-duration="160">
      <div class="min-w-[198px] p-1" role="menu" aria-label="Сортировка">
        <button
          v-for="option in options"
          :key="option.id"
          v-close-popup
          type="button"
          role="menuitemradio"
          :aria-checked="modelValue === option.id"
          class="flex h-9 w-full items-center justify-between gap-5 rounded-[var(--radius-control)] border-0 px-3 text-left text-[13px] text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)] aria-checked:text-[color:var(--fg)]"
          @click="$emit('update:modelValue', option.id)"
        >
          {{ option.label }}
          <Icon v-if="modelValue === option.id" name="mingcute:check-line" :size="15" class="text-[color:var(--accent)]" />
        </button>
        <div v-if="direction" class="mt-1 grid grid-cols-2 gap-1 border-0 border-t border-solid border-[color:var(--line)] pt-1">
          <button v-for="dir in directions" :key="dir" v-close-popup type="button"
            :aria-pressed="direction === dir"
            class="rounded-[var(--radius-control)] border-0 px-2 py-2 text-xs text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] aria-pressed:bg-[var(--surface)] aria-pressed:text-[color:var(--accent)]"
            @click="$emit('update:direction',dir)"
          >{{ dir === 'asc' ? '↑ По возрастанию' : '↓ По убыванию' }}</button>
        </div>
      </div>
    </q-menu>
  </button>
</template>

<script setup lang="ts" generic="T extends string">
import { computed, ref } from "vue";

const props = defineProps<{
  modelValue: T;
  direction?: "asc" | "desc";
  options: { id: T; label: string }[];
}>();
defineEmits<{
  "update:modelValue": [value: T];
  "update:direction": [value: "asc" | "desc"];
}>();
const directions = ["asc", "desc"] as const;
const open = ref(false);
const label = computed(() => props.options.find(item => item.id === props.modelValue)?.label ?? "Сортировка");
</script>
