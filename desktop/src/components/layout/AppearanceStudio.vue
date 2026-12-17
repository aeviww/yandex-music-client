<template>
  <SettingsCard>
    <SettingsRow column label="Мои темы" description="Сохрани цвета, шрифты и расположение элементов для быстрого переключения.">
      <div class="w-full text-[13px] [&_button]:rounded-[var(--radius-control)] [&_button]:border-0 [&_button]:px-3 [&_button]:py-2 [&_button]:transition-colors [&_button:hover]:bg-[var(--hover)]">
        <div v-for="item in presets" :key="item.name" class="mt-2 flex gap-1">
          <button class="flex-1 truncate bg-[var(--surface-2)] text-left" @click="load(item.values)">{{ item.name }}</button>
          <button class="bg-transparent" :aria-label="'Удалить ' + item.name" @click="store(presets.filter(p => p !== item))">✕</button>
        </div>
        <form class="mt-3 flex gap-2" @submit.prevent="save">
          <input v-model.trim="name" class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-solid border-[color:var(--line)] bg-transparent px-3" placeholder="Название темы" maxlength="40">
          <button class="bg-[var(--accent)] text-[color:var(--on-accent)] hover:!bg-[var(--accent)] disabled:opacity-40" :disabled="!name || presets.some(p => p.name === name)">Сохранить</button>
        </form>
        <p v-if="presets.some(p => p.name === name)" class="mt-2 text-[color:var(--fg-dim)]">Это название уже занято</p>
        <p v-if="error" role="alert" class="mt-2 text-red-400">{{ error }}</p>
      </div>
    </SettingsRow>
    <SettingsRow column label="Дополнительные цвета">
      <div class="grid w-full grid-cols-2 gap-3">
        <ColorField label="Боковая панель" :value="s.secondaryBackground || '#060607'" @change="ui.set('secondaryBackground', $event)" />
        <ColorField label="Разделители" :value="s.separator || '#303034'" @change="ui.set('separator', $event)" />
      </div>
      <button v-if="s.secondaryBackground || s.separator" class="mt-2 border-0 text-xs text-[var(--accent)]" @click="load({ secondaryBackground: '', separator: '' })">Использовать цвета темы</button>
    </SettingsRow>
    <SettingSlider v-for="[key,label,min,max] in ranges" :key="key" :label="label" :model-value="s[key]" :min="min" :max="max" :step="1" :suffix="key === 'contrast' || key === 'panelOpacity' ? '%' : ' px'" description="" @update:model-value="ui.set(key, $event)" />
    <SettingsRow label="Размер плеера">
      <div class="flex gap-2 text-[13px] [&_button]:rounded-[var(--radius-control)] [&_button]:border-0 [&_button]:bg-[var(--surface-2)] [&_button]:px-3 [&_button]:py-2 [&_button]:transition-colors [&_button:hover]:bg-[var(--hover)]">
        <button @click="load({ playerHeight: 66, playerCoverSize: 44, playerGap: 4 })">Компактный</button>
        <button @click="load({ playerHeight: 78, playerCoverSize: 48, playerGap: 6 })">Обычный</button>
        <button @click="load({ playerHeight: 102, playerCoverSize: 78, playerGap: 8 })">Расширенный</button>
      </div>
    </SettingsRow>
    <SettingToggle v-for="[key,label] in toggles" :key="key" :label="label" :model-value="s[key]" @update:model-value="ui.set(key,$event)" />
    <SettingToggle label="Кнопка текста песни" :model-value="s.playerButtons.lyrics !== 'off'" @update:model-value="ui.set('playerButtons',{ ...s.playerButtons, lyrics: $event ? 'right' : 'off' })" />
    <button class="w-full border-0 py-4 text-sm text-[var(--fg-dim)] transition-colors hover:text-[var(--fg)]" @click="load(snapshot(defaultInterfaceSettings))">Вернуть исходное оформление</button>
  </SettingsCard>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { useUiStore, defaultInterfaceSettings } from "@/stores/ui";

import { ranges as allRanges, toggles, snapshot, applyAppearance, type Appearance, type Preset } from "@/stores/ui/appearance";

import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingSlider from "@/components/settings/SettingSlider.vue";
import SettingToggle from "@/components/settings/SettingToggle.vue";
import ColorField from "@/components/settings/ColorField.vue";
const ranges = allRanges.filter(([key]) => !["sidebarWidth", "pagePadding", "cardSize", "radius"].includes(key));
const ui = useUiStore();
const s = computed(() => ui.settings);
const storageKey = "mashiro.appearance.presets";
const name = ref("");
const error = ref("");
const presets = ref<Preset[]>([]);
try {
  const saved = JSON.parse(localStorage.getItem(storageKey) || "[]");
  if (Array.isArray(saved)) presets.value = saved.filter(item => item?.name && item?.values);
} catch {
  error.value = "Не удалось прочитать темы";
}

function store(next: Preset[]) {
  try {
    localStorage.setItem(storageKey,JSON.stringify(next));
    presets.value = next;
    error.value = "";
  } catch {
    error.value = "Не удалось сохранить темы";
  }
}

function save() {
  if (!name.value || presets.value.some(p => p.name === name.value)) return;
  store([...presets.value,{ name: name.value, values: snapshot(s.value) }]);
  if (!error.value) name.value = "";
}

function load(values: Partial<Appearance>) {
  applyAppearance(s.value, values);
  ui.apply();
}
</script>
