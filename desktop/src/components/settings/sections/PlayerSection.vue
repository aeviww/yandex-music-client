<template>
  <SettingsSection
    id="settings-player"
    title="Плеер"
    description="Настрой нижнюю панель и выбери расположение кнопок."
    icon="ph:play-fill"
  >
    <SettingsCard>
      <AppearanceFile asset="marker" label="Картинка или GIF на шкале трека" />
          <SettingsRow label="Размер плеера">
        <SizeChoices kind="player" />
      </SettingsRow>
      <SettingsRow label="Точная настройка" description="Высота, отступы, обложка и полоса воспроизведения.">
        <button :class="BUTTON_ACCENT_OUTLINE" type="button" @click="editOnPlayer">Настроить на плеере</button>
      </SettingsRow>
      <SettingToggle label="Показывать обложку" :model-value="ui.settings.showPlayerArtwork" @update:model-value="ui.set('showPlayerArtwork', $event)" />
      <SettingToggle v-if="ui.settings.showPlayerArtwork" label="Обложка справа от названия" :model-value="ui.settings.artworkRight" @update:model-value="ui.set('artworkRight', $event)" />
      <SettingToggle label="Название и исполнитель" :model-value="ui.settings.showTrackInfo" @update:model-value="ui.set('showTrackInfo', $event)" />
      <SettingsRow column label="Кнопки плеера" description="Выбери часть панели для каждой кнопки. Стрелки меняют порядок внутри неё.">
        <PlayerControlsEditor />
      </SettingsRow>
      <SettingToggle
        label="Визуализатор"
        description="Живой спектр звука фоном в нижней панели. Требует воспроизведения."
        :model-value="ui.settings.playerVisualizer"
        @update:model-value="ui.set('playerVisualizer', $event)"
      />

      <template v-if="ui.settings.playerVisualizer">
        <SettingsRow label="Форма спектра">
          <div class="flex gap-2">
            <button v-for="mode in modes" :key="mode.id" type="button"
              :aria-pressed="ui.settings.spectrumStyle === mode.id"
              :class="ui.settings.spectrumStyle === mode.id ? BUTTON_ACCENT_OUTLINE : BUTTON"
              @click="ui.set('spectrumStyle', mode.id)">{{ mode.label }}</button>
          </div>
        </SettingsRow>
        <SettingToggle label="Акцентный цвет спектра" :model-value="ui.settings.spectrumAccent"
          @update:model-value="ui.set('spectrumAccent', $event)" />
        <SettingsRow label="Яркость эффекта">
          <div class="flex items-center gap-3">
            <input type="range" min="5" max="100" step="5" aria-label="Яркость эффекта"
              :value="ui.settings.spectrumOpacity"
              @input="ui.set('spectrumOpacity', Number(($event.target as HTMLInputElement).value))" />
            <span class="tabular-nums">{{ ui.settings.spectrumOpacity }}%</span>
          </div>
        </SettingsRow>
      </template>

      <SettingToggle
        label="Время и длительность"
        description="Текущее время и длительность по краям полосы прогресса."
        :model-value="ui.settings.playerShowTimes"
        @update:model-value="ui.set('playerShowTimes', $event)"
      />

      <SettingsRow
        label="Сбросить размеры плеера"
        description="Высота, отступы и пропорции вернутся к исходным."
      >
        <button :class="BUTTON" type="button" @click="ui.resetPlayerLayout()">
          Сбросить
        </button>
      </SettingsRow>

      <SettingsRow
        label="Сбросить раскладку кнопок"
        description="Кнопки плеера и мини-плеера вернутся на свои места."
      >
        <button :class="BUTTON" type="button" @click="ui.resetPlayerButtons()">
          Сбросить
        </button>
      </SettingsRow>
    </SettingsCard>
  </SettingsSection>
</template>

<script setup lang="ts">
import AppearanceFile from "@/components/AppearanceFile.vue";
import SizeChoices from "@/components/layout/SizeChoices.vue";
import PlayerControlsEditor from "@/components/player/PlayerControlsEditor.vue";
import { useRoute, useRouter } from "vue-router";
import SettingToggle from "@/components/settings/SettingToggle.vue";
import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import { BUTTON, BUTTON_ACCENT_OUTLINE } from "@/components/settings/classes";
import { useUiStore } from "@/stores/ui/index";

const ui = useUiStore();
const route = useRoute();
const router = useRouter();

function editOnPlayer() {
  ui.playerEditReturnPath = router.resolve({
    path: "/settings",
    query: { ...route.query, section: "player" },
  }).fullPath;
  if (!ui.settings.playerEditMode) ui.togglePlayerEdit(true);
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

const modes = [
  { id: "bars", label: "Полосы" },
  { id: "mirror", label: "Зеркало" },
  { id: "dots", label: "Точки" },
] as const;
</script>
