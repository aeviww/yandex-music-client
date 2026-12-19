<template>
  <SettingsSection id="settings-developer" title="Для разработчиков" icon="ph:terminal-window">
    <SettingsCard>
      <SettingToggle label="Кодек и битрейт в плеере" :model-value="ui.settings.showStreamQuality"
        @update:model-value="ui.set('showStreamQuality', $event)" />
      <SettingToggle label="Выводить качество потока в консоль" description="До перезапуска приложения. В журнал попадут названия треков."
        :model-value="logging" @update:model-value="toggleLogging" />
    </SettingsCard>

    <SettingsCard>
      <SettingsRow label="Инструменты разработчика">
        <button :class="BUTTON" @click="openTools"><Icon name="ph:terminal-window" :size="15" />Открыть DevTools</button>
      </SettingsRow>
      <SettingsRow label="Мастер настройки">
        <button :class="BUTTON" @click="wizard = true">Открыть мастер</button>
      </SettingsRow>
      <SettingsRow label="Кеш аудиопотоков и текстов">
        <button :class="BUTTON" :disabled="clearing" @click="clearStreams">Очистить кеш</button>
      </SettingsRow>
      <SettingsRow label="Перезапуск приложения">
        <button :class="BUTTON" @click="restart">Перезапустить</button>
      </SettingsRow>
    </SettingsCard>

    <SettingsCard>
      <SettingsRow label="Сброс приложения" description="Выйти из аккаунта и вернуть начальные настройки.">
        <button :class="BUTTON" class="danger" @click="confirmReset">Сбросить…</button>
      </SettingsRow>
    </SettingsCard>
    <q-dialog v-model="confirming" :persistent="busy">
      <div class="reset-box">
        <h3>Сбросить mashiro?</h3>
        <p>Приложение удалит сохранённый вход в Яндекс, токен Genius, настройки, пресеты, кеш и индекс музыки. Скачанные файлы и плейлисты в Яндексе останутся.</p>
        <SettingToggle v-model="forgetSeed" :disabled="busy" label="Удалить сид-фразу совместного прослушивания"
          description="Без копии фразы восстановить этот профиль не получится." />
        <p v-if="failure" class="danger" role="alert">{{ failure }}</p>
        <div class="actions">
          <button :class="BUTTON" :disabled="busy" @click="confirming = false">Отмена</button>
          <button :class="BUTTON" class="danger" :disabled="busy" @click="reset">{{ busy ? 'Сброс…' : 'Сбросить и перезапустить' }}</button>
        </div>
      </div>
    </q-dialog>
  </SettingsSection>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { Notify } from "quasar";
import { invoke } from "@tauri-apps/api/core";
import { api } from "@/api/client";
import { useUiStore } from "@/stores/ui";
import { isQualityLogging, setQualityLogging } from "@/lib/log";
import { wizard } from "@/lib/network";
import { BUTTON } from "../classes";
import SettingsSection from "../SettingsSection.vue";
import SettingsCard from "../SettingsCard.vue";
import SettingsRow from "../SettingsRow.vue";
import SettingToggle from "../SettingToggle.vue";

const ui = useUiStore();
const logging = ref(isQualityLogging());
const clearing = ref(false);
const confirming = ref(false);
const forgetSeed = ref(false);
const busy = ref(false);
const failure = ref("");
function toggleLogging(enabled: boolean) {
  logging.value = enabled;
  setQualityLogging(enabled);
}
function warn(message: string) {
  Notify.create({ type: "negative", message });
}
async function openTools() {
  try { await invoke("open_developer_tools"); }
  catch { warn("Не удалось открыть DevTools"); }
}
async function clearStreams() {
  clearing.value = true;
  try {
    await Promise.all([api.clearStreamCache(), api.geniusClearCache(), api.lrclibClearCache()]);
    Notify.create({ message: "Кеш очищен" });
  } catch { warn("Не удалось полностью очистить кеш"); }
  finally { clearing.value = false; }
}
async function restart() {
  try { await invoke("restart_client"); }
  catch { warn("Не удалось перезапустить приложение"); }
}
function confirmReset() {
  forgetSeed.value = false;
  failure.value = "";
  confirming.value = true;
}
async function reset() {
  if (busy.value) return;
  busy.value = true;
  failure.value = "";
  try {
    await invoke("reset_profile", { forgetSeed: forgetSeed.value });
    sessionStorage.clear();
    localStorage.setItem("mashiro.resetPending", "1");
    await invoke("restart_client");
  } catch {
    failure.value = "Сброс не завершён. Часть данных могла быть удалена. Повтори попытку.";
    busy.value = false;
  }
}
</script>

<style scoped>
.reset-box {
  width: min(440px, 94vw);
  background: var(--surface);
  color: var(--fg);
  border-radius: var(--radius);
  padding: 24px;
}
.reset-box h3 { margin: 0; font: 600 21px/1.3 var(--app-font); }
.reset-box p { margin: 14px 0; color: var(--fg-dim); line-height: 1.55; }
.reset-box :deep([role="switch"]) { padding: 14px 0; border-block: 1px solid var(--line); }
.actions { display: flex; justify-content: flex-end; gap: 10px; flex-wrap: wrap; margin-top: 22px; }
.danger { color: color-mix(in srgb, #f44552 78%, var(--fg)) !important; }
</style>
