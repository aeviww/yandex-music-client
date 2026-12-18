<template>
  <section ref="root" class="mt-[calc(var(--space)*1.65)] min-w-0" :aria-label="title">
    <div class="mb-3 flex min-w-0 items-center gap-2">
      <h2 class="m-0 min-w-0 truncate text-[length:var(--section-title)] font-semibold leading-tight tracking-[-0.025em]">{{ title }}</h2>
      <router-link v-if="to" :to="to" class="ml-1 inline-flex shrink-0 items-center gap-0.5 text-xs !text-[color:var(--fg-dim)] hover:!text-[color:var(--fg)]">
        Все <Icon name="mingcute:right-line" :size="13" />
      </router-link>
      <div v-if="pages > 1" class="ml-auto flex items-center gap-1">
        <span class="mr-1 text-xs tabular-nums text-[color:var(--fg-dim)]" aria-live="polite">{{ page + 1 }} / {{ pages }}</span>
        <button v-for="dir in directions" :key="dir" type="button" :disabled="page + dir < 0 || page + dir >= pages"
          :aria-label="(dir < 0 ? 'Назад, ' : 'Дальше, ') + title" class="grid size-7 place-items-center rounded-full border-0 bg-transparent transition-colors enabled:hover:bg-[var(--hover)] disabled:opacity-30"
          @click="page += dir">
          <Icon :name="dir < 0 ? 'mingcute:left-line' : 'mingcute:right-line'" :size="16" />
        </button>
      </div>
    </div>
    <Transition mode="out-in" enter-active-class="transition-opacity duration-150" leave-active-class="transition-opacity duration-100" enter-from-class="opacity-0" leave-to-class="opacity-0">
      <div :key="page" class="grid min-w-0 gap-x-[var(--space)] gap-y-2" :class="grids[columns - 1]">
        <slot :items="items.slice(page * size, (page + 1) * size)" />
      </div>
    </Transition>
  </section>
</template>

<script setup lang="ts" generic="T">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useUiStore } from "@/stores/ui/index";

const props = defineProps<{ items: T[]; title: string; to?: string; compact?: boolean }>();
const ui = useUiStore();
const grids = ["grid-cols-1", "grid-cols-2", "grid-cols-3", "grid-cols-4", "grid-cols-5", "grid-cols-6", "grid-cols-7", "grid-cols-8", "grid-cols-9", "grid-cols-10", "grid-cols-11", "grid-cols-12"];
const directions = [-1, 1];
const root = ref<HTMLElement>();
const width = ref(0);
const page = ref(0);
const columns = computed(() => {
  const gap = ui.settings.spacing;
  const min = props.compact ? Math.max(196, ui.settings.cardSize + 68) : ui.settings.cardSize;
  return Math.min(grids.length, Math.max(1, Math.floor((width.value + gap) / (min + gap))));
});
const size = computed(() => columns.value * (props.compact ? 2 : 1));
const pages = computed(() => Math.ceil(props.items.length / size.value));
watch(pages, n => { page.value = Math.max(0, Math.min(page.value, n - 1)); });
let observer: ResizeObserver;
onMounted(() => {
  width.value = root.value!.clientWidth;
  observer = new ResizeObserver(([entry]) => { if (entry) width.value = entry.contentRect.width; });
  observer.observe(root.value!);
});
onBeforeUnmount(() => observer?.disconnect());
</script>
