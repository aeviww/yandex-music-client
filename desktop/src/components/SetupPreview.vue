<template>
  <div
    ref="frame"
    class="frame"
    :style="{ '--scale': scale }"
    aria-label="Интерфейс mashiro"
    @wheel="scrollPreview"
  >
    <div class="stage" :inert="!editSidebar || undefined">
      <MainLayout preview :edit-sidebar="editSidebar" :preview-scale="scale">
        <HomePage />
      </MainLayout>
    </div>
  </div>
</template>
<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount, watch } from "vue";
import MainLayout from "@/layouts/MainLayout.vue";
import HomePage from "@/pages/HomePage.vue";

import { useAuthStore } from "@/stores/auth";
import { useLibraryStore } from "@/stores/library";
import { settings } from "@/lib/network";

const props = defineProps<{ editSidebar: boolean }>();
const auth = useAuthStore();
const library = useLibraryStore();
const frame = ref<HTMLElement>();
const width = ref(0);
const height = ref(0);
const scale = computed(() =>
  Math.min(1, (width.value || 1040) / 940, (height.value || 500) / 380),
);
const resize = new ResizeObserver(([entry]) => {
  width.value = entry.contentRect.width;
  height.value = entry.contentRect.height;
});
onMounted(() => resize.observe(frame.value!));
onBeforeUnmount(() => resize.disconnect());

// On first launch the primary layout hasn't mounted to populate the library yet.
watch(
  () => auth.profile?.uid,
  (uid) => {
    if (uid && !settings.done && !library.playlists.length) void library.init();
  },
  { immediate: true },
);

// Keep navigation and playback inert while allowing inspection of long lists.
function scrollPreview(event: WheelEvent) {
  const el = frame.value;
  if (!el || props.editSidebar) return;
  const side = el.querySelector(".q-drawer--left");
  const area =
    side && event.clientX < side.getBoundingClientRect().right
      ? side
      : el.querySelector(".q-page");
  const scroll = area?.querySelector(".q-scrollarea__container");
  scroll?.scrollBy(event.deltaX / scale.value, event.deltaY / scale.value);
}
</script>
<style scoped>
.frame {
  position: relative;
  min-height: 0;
  min-width: 0;
  overflow: hidden;
  isolation: isolate;
  border-radius: 16px;
  background: var(--bg);
  border: 1px solid var(--line);
  box-shadow: 0 14px 34px #0002;
}
.stage {
  position: absolute;
  top: 0;
  left: 0;
  width: calc(100% / var(--scale));
  height: calc(100% / var(--scale));
  transform: scale(var(--scale));
  transform-origin: top left;
  font: 14px/1.5 var(--app-font);
  color: var(--fg);
}
.stage :deep(.q-layout) {
  min-height: 100% !important;
  height: 100%;
}
.stage :deep(.q-page) {
  height: calc(100% - 1px) !important;
}
.stage :deep(.q-page-container) {
  height: 100%;
}
</style>
