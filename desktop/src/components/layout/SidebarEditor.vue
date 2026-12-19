<template>
  <div
    :class="inline ? 'w-full' : 'fixed z-[2600] flex w-[min(372px,calc(100vw-28px))] flex-col overflow-hidden rounded-[var(--radius-panel)] border border-solid border-[color:var(--line)] bg-[var(--editor-bg)] shadow-[var(--elev-2)] top-[calc(var(--header-space)+12px)] left-[calc(var(--sidebar-width)+12px)] max-h-[calc(100vh-var(--player-height)-var(--header-space)-26px)]'"
    @contextmenu.stop.prevent
    @pointerdown.stop
  >
    <div v-if="!inline" class="flex items-center justify-between gap-[10px] px-[13px] pt-[10px] pb-[9px]">
      <span
        class="text-[color:var(--fg-faint)] text-xs font-semibold tracking-[0.02em]"
      >
        Боковая панель
      </span>
      <div class="flex items-center gap-[2px]">
        <button
          type="button"
          class="h-7 px-[7px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-faint)] text-xs cursor-pointer transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
          @click="ui.resetSidebarCustomizations()"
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
      <SizeChoices kind="sidebar" class="mb-3" />
      <EditRange
        label="Ширина панели"
        suffix=" px"
        :min="184"
        :max="320"
        :step="2"
        :model-value="ui.settings.sidebarWidth"
        @update:model-value="ui.set('sidebarWidth', $event)"
      />

      <EditSwitch label="Показывать кнопку настройки" :model-value="ui.settings.showSidebarEditButton" @update:model-value="ui.set('showSidebarEditButton', $event)" />
      <EditSwitch label="Обложки плейлистов" :model-value="ui.settings.showPlaylistCovers" @update:model-value="ui.set('showPlaylistCovers', $event)" />
      <p v-if="!inline" class="mb-2 mt-3 text-xs text-[color:var(--fg-dim)]">Перетаскивай пункты или меняй порядок стрелками.</p>
      <p v-if="inline" class="mt-4 text-sm text-[color:var(--fg-dim)]">Перетаскивай пункты прямо в боковой панели. Потяни за её край, чтобы изменить ширину.</p>
      <SortableNavList v-else
        :items="ui.settings.sidebarItems"
        :default-items="defaultSidebarItems"
        :catalog="sidebarCatalog"
        :custom-labels="ui.settings.sidebarLabels"
        :custom-icons="ui.settings.sidebarIcons"
        :can-edit-icon="true"
        :can-edit-label="true"
        active-title="Пункты меню"
        hidden-title="Скрытые пункты"
        @update:items="updateItems"
        @update-label="ui.setSidebarItemLabel"
        @update-icon="ui.setSidebarItemIcon"
        @reset-order="ui.resetSidebarOrder()"
        @reset-appearance="ui.resetSidebarAppearance()"
        @reset-all="ui.resetSidebarCustomizations()"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import EditSwitch from "@/components/player/EditSwitch.vue";
import SizeChoices from "@/components/layout/SizeChoices.vue";
import EditRange from "@/components/player/EditRange.vue";
import SortableNavList from "@/components/settings/SortableNavList.vue";
import type { NavCatalogEntry } from "@/components/settings/SortableNavList.vue";
import { navItemCatalog } from "@/constants/navigation";
import { defaultSidebarItems, useUiStore } from "@/stores/ui/index";
import type { NavItemId } from "@/stores/ui/index";

defineProps<{ inline?: boolean }>();
const ui = useUiStore();


const sidebarCatalog = navItemCatalog as NavCatalogEntry<NavItemId>[];

function updateItems(items: NavItemId[]) {
  const next = [...items];
  if (!next.includes("home")) next.unshift("home");
  ui.set("sidebarItems", next);
}
</script>
