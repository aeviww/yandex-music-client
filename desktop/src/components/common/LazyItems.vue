<template>
  <template v-for="(item, i) in visible" :key="itemKey?.(item) ?? `${item.id}-${i}`">
    <slot :item="item" :index="i" />
  </template>
  <div ref="sentinel" class="w-full h-[1px]" />
</template>

<script setup lang="ts" generic="T extends { id: string | number }">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";

const props = withDefaults(
  defineProps<{ items: T[]; initial?: number; step?: number; preserveCount?: boolean; itemKey?: (item: T) => string }>(),
  { initial: 24, step: 24 },
);

const count = ref(props.initial);
const sentinel = ref<HTMLElement | null>(null);
let observer: IntersectionObserver | null = null;

const visible = computed(() => props.items.slice(0, count.value));

function more() {
  if (count.value >= props.items.length) return;
  count.value = Math.min(props.items.length, count.value + props.step);
}

watch(
  () => props.items,
  () => {
    if (!props.preserveCount) count.value = props.initial;
  },
);

onMounted(() => {
  if (!sentinel.value) return;
  observer = new IntersectionObserver(
    (entries) => {
      if (entries.some((entry) => entry.isIntersecting)) more();
    },
    { rootMargin: "500px 0px" },
  );
  observer.observe(sentinel.value);
});

onBeforeUnmount(() => {
  observer?.disconnect();
  observer = null;
});
</script>
