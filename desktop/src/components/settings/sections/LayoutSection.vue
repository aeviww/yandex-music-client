<template>
  <SettingsSection
    id="settings-layout"
    title="Интерфейс"
    description="Размеры, навигация, боковая панель и секции главной страницы."
    icon="ph:sidebar"
  >
    <div class="space-y-4">
      <SettingsCard>
        <AppearanceFile asset="background" label="Фон приложения" />
        <AppearanceFile asset="font" label="Шрифт из файла" />
        <ArtworkControls />
      </SettingsCard>
      <SettingsChoice v-model="panel" :options="[
        { value: 'sidebar', label: 'Боковая панель' },
        { value: 'home', label: 'Главное' },
        { value: 'topbar', label: 'Верхняя панель' },
        { value: 'sizes', label: 'Размеры и вид' },
        { value: 'edit', label: 'Кнопки настройки' },
      ]" />
      <SettingsCard v-if="panel === 'edit'">
        <SettingsRow label="Кнопки настройки" description="Выбери, где показывать карандаш. Даже со скрытыми кнопками всё можно изменить в настройках." />
        <SettingToggle label="На главной" :model-value="ui.settings.showHomeEditButton" @update:model-value="ui.set('showHomeEditButton', $event)" />
        <SettingToggle label="В боковой панели" :model-value="ui.settings.showSidebarEditButton" @update:model-value="ui.set('showSidebarEditButton', $event)" />
        <SettingToggle label="В плеере" :model-value="ui.playerZone('edit') !== 'off'" @update:model-value="ui.setPlayerZone('edit', $event ? 'right' : 'off')" />
      </SettingsCard>
      <SettingsCard v-if="panel === 'sidebar'">
        <SettingsRow
          column
          label="Боковая панель"
          description="Меняй ширину, порядок и видимость пунктов."
        >

          <div class="mt-2 flex flex-wrap items-center gap-3">
            <button
              :class="BUTTON_ACCENT_OUTLINE"
              type="button"
              @click="startEdit('sidebar')"
            >
              <Icon name="ph:sidebar" :size="15" />
              Настроить на месте
            </button>
            <button :class="BUTTON" type="button" @click="resetSidebar">
              Сбросить
            </button>
          </div>
        </SettingsRow>
        <SidebarEditor inline />
      </SettingsCard>

      <SettingsCard v-if="panel === 'home'">
        <SettingsRow
          column
          label="Раздел «Главное»"
          description="Выбери, что показывать при запуске."
        >

          <div class="mt-2 flex flex-wrap items-center gap-3">
            <button
              :class="BUTTON_ACCENT_OUTLINE"
              type="button"
              @click="startEdit('home')"
            >
              <Icon name="ph:house" :size="15" />
              Открыть главное
            </button>
            <button :class="BUTTON" type="button" @click="resetHome">
              Сбросить
            </button>
          </div>
        </SettingsRow>
        <HomeEditor inline />
      </SettingsCard>
      <SettingsCard v-if="panel === 'topbar'">
        <SettingsRow
          column
          label="Верхнее меню"
          description="Верхняя панель настраивается целиком: логотип, поиск, аккаунт, кнопки окна и ссылки профиля."
        >

          <div class="mt-2 flex flex-wrap items-center gap-3">
            <button
              :class="BUTTON_ACCENT_OUTLINE"
              type="button"
              @click="startEdit('topbar')"
            >
              <Icon name="ph:layout" :size="15" />
              Редактировать верхнее меню
            </button>
            <button :class="BUTTON" type="button" @click="resetTopbar">
              Сбросить
            </button>
          </div>
        </SettingsRow>
      </SettingsCard>

      <SettingsCard v-if="panel === 'sizes'">
        <div class="px-5 pb-2 pt-4">
          <div
            class="text-[10.5px] font-semibold uppercase tracking-[0.08em] text-[color:var(--fg-faint)]"
          >
            Размеры и отображение
          </div>
        </div>

        <SettingSlider
          v-for="item in sliders"
          :key="item.key"
          :label="item.label"
          :description="item.description"
          :model-value="ui.settings[item.key]"
          :min="item.min"
          :max="item.max"
          :step="item.step"
          :suffix="item.suffix"
          @update:model-value="ui.set(item.key, $event)"
        />

        <SettingsRow
          label="Плотность списков"
          description="Высота строк с треками."
        >
          <SettingsChoice
            :model-value="ui.settings.density"
            :options="densities"
            @update:model-value="ui.set('density', $event)"
          />
        </SettingsRow>

        <SettingsRow
          label="Форма обложек"
          description="Отдельно от общего скругления интерфейса."
        >
          <SettingsChoice
            :model-value="ui.settings.coverStyle"
            :options="coverStyles"
            @update:model-value="ui.set('coverStyle', $event)"
          />
        </SettingsRow>
      </SettingsCard>

    </div>
  </SettingsSection>
</template>

<script setup lang="ts">
import AppearanceFile from "@/components/AppearanceFile.vue";
import ArtworkControls from "@/components/ArtworkControls.vue";
import SidebarEditor from "@/components/layout/SidebarEditor.vue";
import HomeEditor from "@/components/layout/HomeEditor.vue";
import { ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import SettingToggle from "@/components/settings/SettingToggle.vue";
import SettingSlider from "@/components/settings/SettingSlider.vue";
import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsChoice from "@/components/settings/SettingsChoice.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import {
  BUTTON,
  BUTTON_ACCENT_OUTLINE,
} from "@/components/settings/classes";
import type { CoverStyle, Density } from "@/stores/ui/index";
import { useUiStore } from "@/stores/ui/index";

const ui = useUiStore();
const panel = ref("sidebar");
const route = useRoute();
const router = useRouter();

type SliderKey =
  | "textScale"
  | "radius"
  | "pagePadding"
  | "cardSize"
  | "sidebarWidth"
  | "searchWidth";

const sliders: Array<{
  key: SliderKey;
  label: string;
  description: string;
  min: number;
  max: number;
  step: number;
  suffix: string;
}> = [
  {
    key: "textScale",
    label: "Масштаб текста",
    description: "Текст в навигации, меню, плеере и на страницах.",
    min: 85,
    max: 125,
    step: 1,
    suffix: "%",
  },
  {
    key: "radius",
    label: "Скругление",
    description: "Карточки, меню, кнопки, поля и переключатели.",
    min: 0,
    max: 24,
    step: 1,
    suffix: " px",
  },
  {
    key: "pagePadding",
    label: "Отступы страниц",
    description: "Расстояние между содержимым и краями окна.",
    min: 16,
    max: 64,
    step: 2,
    suffix: " px",
  },
  {
    key: "cardSize",
    label: "Размер карточек",
    description: "Обложки на главной странице и в подборках.",
    min: 120,
    max: 210,
    step: 2,
    suffix: " px",
  },
  {
    key: "sidebarWidth",
    label: "Ширина боковой панели",
    description: "Навигация и список плейлистов.",
    min: 184,
    max: 320,
    step: 2,
    suffix: " px",
  },
  {
    key: "searchWidth",
    label: "Ширина поиска",
    description: "Поисковая строка в верхней панели.",
    min: 240,
    max: 540,
    step: 10,
    suffix: " px",
  },
];

const densities: Array<{ value: Density; label: string }> = [
  { value: "compact", label: "Плотно" },
  { value: "comfortable", label: "Обычно" },
  { value: "spacious", label: "Свободно" },
];

const coverStyles: Array<{ value: CoverStyle; label: string }> = [
  { value: "square", label: "Строго" },
  { value: "soft", label: "Мягко" },
  { value: "rounded", label: "Круглее" },
];

function startEdit(kind: "sidebar" | "topbar" | "home") {
  ui.chromeEditReturnPath = router.resolve({
    path: "/settings",
    query: { ...route.query, section: "layout" },
  }).fullPath;

  if (kind === "home") {
    ui.toggleHomeEdit(true);
    void router.push("/");
    return;
  }

  if (kind === "sidebar") ui.toggleSidebarEdit(true);
  else ui.toggleTopbarEdit(true);
  closeSettings();
}

function closeSettings() {
  const back = window.history.state?.back;
  if (typeof back === "string" && back && !back.startsWith("/settings")) {
    router.back();
  } else {
    void router.replace("/");
  }
}

function resetSidebar() {
  ui.resetSidebarCustomizations();
}

function resetTopbar() {
  ui.resetTopbarCustomizations();
}

function resetHome() {
  ui.resetHomeSectionCustomizations();
}
</script>
