<template>
  <div class="appearance">
    <div class="field">
      <span>Тема</span>
      <InterfaceSelect
        label="Тема"
        :options="themes"
        :model-value="ui.settings.theme"
        @update:model-value="ui.set('theme', $event)"
      />
    </div>
    <div class="field">
      <span>Шрифт</span>
      <InterfaceSelect
        label="Шрифт"
        :options="availableFonts"
        :model-value="ui.settings.appFont"
        @update:model-value="ui.set('appFont', $event)"
      />
    </div>
    <div class="font-preview">Моя волна · 01:23</div>
    <div class="field">
      <span>Акцент</span>
      <div class="colors">
        <button
          v-for="color in colors"
          :key="color.value"
          :title="color.label"
          :aria-label="color.label"
          :aria-pressed="ui.settings.accent === color.value"
          :style="{ backgroundColor: color.value }"
          @click="ui.set('accent', color.value)"
        >
          <Icon
            v-if="ui.settings.accent === color.value"
            name="ph:check-bold"
            :size="16"
          />
        </button>
      </div>
    </div>
    <SettingToggle
      class="!px-0"
      label="Анимации интерфейса"
      :model-value="ui.settings.animations"
      @update:model-value="ui.set('animations', $event)"
    />
  </div>
</template>
<script setup lang="ts">
import { computed } from "vue";
import {
  useUiStore,
  themeNames,
  accentColors,
  themePalettes,
} from "@/stores/ui";
import { appFontStack } from "@/stores/ui/apply";
import { fonts } from "@/stores/ui/fontOptions";
import InterfaceSelect from "./layout/InterfaceSelect.vue";
import SettingToggle from "./settings/SettingToggle.vue";
const ui = useUiStore();
const themes = computed(() => {
  const options = themeNames.map((theme) => {
    const { background, surface2, text } = themePalettes[theme.value];
    return {
      ...theme,
      palette: `linear-gradient(110deg,${background} 44%,${surface2} 44% 77%,${text} 77%)`,
    };
  });
  return ui.settings.theme === "custom"
    ? [
        {
          value: "custom" as const,
          label: "Своя палитра",
          palette: ui.settings.customBackground,
        },
        ...options,
      ]
    : options;
});
const colors = [{ label: "Персиковый", value: "#ffb59e" }, ...accentColors];
if (!colors.some((c) => c.value === ui.settings.accent))
  colors.push({ label: "Свой цвет", value: ui.settings.accent });

const availableFonts = computed(() =>
  fonts
    .filter(
      (font) =>
        font.value !== "custom" ||
        ui.settings.appFontCustom.trim() ||
        ui.settings.appFont === "custom",
    )
    .map((font) => ({
      ...font,
      font: appFontStack({
        appFont: font.value,
        appFontCustom: ui.settings.appFontCustom,
      }),
    })),
);
</script>
<style scoped>
.font-preview {
  font: 500 22px/1.35 var(--app-font);
  margin: -10px 0 20px;
  overflow-wrap: anywhere;
}
.field {
  display: grid;
  gap: 10px;
  margin-bottom: 22px;
  font-size: 15px;
  font-weight: 550;
}
.colors {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
  padding: 3px;
}
.colors button {
  cursor: pointer;
  display: grid;
  place-items: center;
  padding: 0;
  width: 30px;
  height: 30px;
  border-radius: 50%;
  color: var(--on-accent);
  transition: transform 0.16s;
}
.colors button:hover {
  transform: scale(1.1);
}
.colors button[aria-pressed="true"] {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}
.colors button:focus-visible {
  outline: 2px solid var(--fg);
  outline-offset: 4px;
}
.appearance > button {
  border-top: 1px solid var(--edge);
}
</style>
