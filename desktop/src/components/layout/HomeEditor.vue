<template>
  <div
    :class="inline ? 'w-full' : 'fixed right-[12px] z-[2600] flex w-[min(372px,calc(100vw-28px))] flex-col overflow-hidden rounded-[var(--radius-panel)] border border-solid border-[color:var(--line)] bg-[var(--editor-bg)] shadow-[var(--elev-2)] bottom-[calc(var(--player-height)+12px)] max-h-[calc(100vh-var(--player-height)-var(--header-space)-26px)]'"
    @contextmenu.stop.prevent
    @pointerdown.stop
  >
    <div v-if="!inline" class="flex items-center justify-between gap-[10px] px-[13px] pt-[10px] pb-[9px]">
      <span
        class="text-[color:var(--fg-faint)] text-xs font-semibold tracking-[0.02em]"
      >
        Главное
      </span>
      <div class="flex items-center gap-[2px]">
        <button
          type="button"
          class="h-7 px-[7px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-faint)] text-xs cursor-pointer transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
          @click="ui.resetHomeSectionCustomizations()"
        >
          Сбросить
        </button>
        <button
          type="button"
          class="h-7 px-[7px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-dim)] text-xs cursor-pointer transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
          @click="ui.cancelEdit()"
        >
          Отмена
        </button>
        <button
          type="button"
          class="h-7 px-[10px] border-0 rounded-[var(--radius-control)] bg-[var(--accent)] text-[color:var(--on-accent)] text-xs font-[620] cursor-pointer transition-[filter] duration-[120ms] hover:brightness-110"
          @click="ui.finishEdit()"
        >
          Готово
        </button>
      </div>
    </div>

    <div class="min-h-0 flex-1" :class="inline ? 'inline-options' : 'overflow-y-auto px-[13px] pb-[11px]'">
      <div class="mb-3 border-0 border-b border-solid border-[color:var(--line)] pb-3">
        <EditSwitch label="Показывать кнопку настройки" :model-value="ui.settings.showHomeEditButton" @update:model-value="ui.set('showHomeEditButton', $event)" />
        <EditSwitch label="Продолжить слушать" :model-value="ui.settings.homeResume" @update:model-value="ui.set('homeResume', $event)" />
        <EditSwitch label="Моя волна" :model-value="ui.settings.homeWave" @update:model-value="ui.set('homeWave', $event)" />
      </div>
      <p v-if="!inline" class="mb-2 text-xs text-[color:var(--fg-dim)]">Перетаскивай разделы, чтобы менять порядок.</p>
      <SortableNavList
        :items="ui.settings.homeSections"
        :default-items="defaultHomeSections"
        :catalog="homeSectionCatalog"
        :custom-labels="ui.settings.homeLabels"
        :can-edit-icon="false"
        :can-edit-label="true"
        active-title="Секции"
        hidden-title="Скрытые секции"
        @update:items="ui.set('homeSections', $event)"
        @update-label="ui.setHomeSectionLabel"
        @reset-order="ui.resetHomeSectionsOrder()"
        @reset-appearance="ui.resetHomeAppearance()"
        @reset-all="ui.resetHomeSectionCustomizations()"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import EditSwitch from "@/components/player/EditSwitch.vue";
import SortableNavList from "@/components/settings/SortableNavList.vue";
import type { NavCatalogEntry } from "@/components/settings/SortableNavList.vue";
import { homeSectionCatalogList } from "@/constants/navigation";
import { defaultHomeSections, useUiStore } from "@/stores/ui/index";
import type { HomeSectionId } from "@/stores/ui/index";

defineProps<{ inline?: boolean }>();
const ui = useUiStore();


const homeSectionCatalog = homeSectionCatalogList.map((section) => ({
  id: section.id,
  label: section.editorLabel,
  icon: section.icon,
  description: section.description,
})) as NavCatalogEntry<HomeSectionId>[];
</script>
