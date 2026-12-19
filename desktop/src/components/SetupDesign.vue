<template>
  <div
    class="studio"
    :class="{ player: selected.editor === PlayerEditor }"
    @keydown.esc="expanded = false"
  >
    <div class="tabs" :inert="expanded || undefined">
      <button
        v-for="tab in tabs"
        :key="tab.title"
        :aria-pressed="selected === tab"
        @click="selected = tab"
      >
        {{ tab.title }}
      </button>
    </div>
    <div class="preview" :class="{ expanded }">
      <div class="caption">
        <span>{{
          selected.editor === PlayerEditor && !expanded
            ? "Плеер"
            : "Предпросмотр"
        }}</span>
        <button
          type="button"
          :aria-label="expanded ? 'Вернуться' : 'Развернуть предпросмотр'"
          @click="expanded = !expanded"
        >
          <Icon
            :name="
              expanded ? 'mingcute:close-line' : 'mingcute:fullscreen-line'
            "
            :size="16"
          />
          {{ expanded ? "Вернуться" : "Развернуть" }}
        </button>
      </div>
      <SetupPreview :strip="selected.editor === PlayerEditor && !expanded" />
    </div>
    <Transition name="swap" mode="out-in">
      <div class="editor" :key="selected.title" :inert="expanded || undefined">
        <component :is="selected.editor" inline />
      </div>
    </Transition>
  </div>
</template>
<script setup lang="ts">
import SetupPreview from "./SetupPreview.vue";
import { shallowRef, ref } from "vue";
import AppearanceSection from "./settings/sections/AppearanceSection.vue";
import SidebarEditor from "./layout/SidebarEditor.vue";
import HomeEditor from "./layout/HomeEditor.vue";
import PlayerEditor from "./player/PlayerEditor.vue";
const tabs = [
  { title: "Оформление", editor: AppearanceSection },
  { title: "Боковая панель", editor: SidebarEditor },
  { title: "Плеер", editor: PlayerEditor },
  { title: "Главная", editor: HomeEditor },
];
const expanded = ref(false);
const selected = shallowRef(tabs[0]);
</script>
<style scoped>
.studio {
  display: grid;
  grid-template-columns: minmax(0, 1.5fr) minmax(380px, 1fr);
  grid-template-rows: auto minmax(0, 1fr);
  gap: 14px 24px;
  min-height: 0;
  flex: 1;
}
.tabs {
  display: flex;
  grid-column: 1/-1;
  gap: 24px;
  border-bottom: 1px solid var(--line);
  overflow: auto;
}
.tabs button,
.caption button {
  border: 0;
  cursor: pointer;
  font: inherit;
  color: var(--fg-dim);
  background: none;
  padding: 10px 0;
  white-space: nowrap;
  transition: color 0.2s;
}
.tabs button {
  border-bottom: 2px solid transparent;
  font-weight: 600;
}
.tabs button:hover,
.caption button:hover,
.tabs button[aria-pressed="true"] {
  color: var(--fg);
}
.tabs button[aria-pressed="true"] {
  border-color: var(--accent);
}
.preview {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  gap: 8px;
}
.preview:not(.expanded) > .frame {
  flex: 1;
}
.caption,
.caption button {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
}
.caption {
  justify-content: space-between;
  color: var(--fg-dim);
}
.caption button {
  padding: 4px;
}
.preview.expanded {
  position: fixed;
  inset: 0;
  background: var(--bg);
  z-index: 10;
  padding: 12px 20px 20px;
}
.expanded > .frame {
  flex: 1;
}
.editor {
  overflow: auto;
  overscroll-behavior: contain;
  min-height: 0;
  min-width: 0;
  scrollbar-width: thin;
  --fg-faint: var(--fg-dim);
}
.editor :deep(#settings-theme > div:first-child) {
  display: none;
}
.editor :deep(#settings-theme .font-settings) {
  order: 1;
}
.editor :deep(#settings-theme .grid:not(button)) {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}
.editor :deep(#settings-theme .font-settings .grid) {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}
.editor :deep(#settings-theme .truncate) {
  font-size: 12px;
}
.editor :deep([class*="text-[11"]) {
  font-size: 12px;
}
.studio.player {
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: auto auto minmax(0, 1fr);
}
.player .preview:not(.expanded) > .frame {
  flex: auto;
}
.player .editor {
  padding: 14px 4px;
}
@media (max-width: 850px) {
  .studio:not(.player) {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 46%) minmax(0, 1fr);
    gap: 8px;
  }
  .tabs {
    gap: 16px;
    font-size: 13px;
  }
}
.swap-enter-active,
.swap-leave-active {
  transition:
    opacity 0.16s,
    transform 0.2s ease-out;
}
.swap-enter-from,
.swap-leave-to {
  opacity: 0;
  transform: translateY(5px);
}
</style>
