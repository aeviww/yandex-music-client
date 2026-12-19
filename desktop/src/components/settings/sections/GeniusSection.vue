<template>
  <SettingsSection
    id="settings-genius"
    title="Genius"
    description="Для разборов и сведений об авторах нужен токен Genius."
    icon="ph:music-note"
  >
    <SettingsCard>
      <SettingToggle
        :model-value="genius.enabled"
        label="Включить Genius"
        description="В окне текста песни появится второй источник с цитатами и участниками записи."
        @update:model-value="genius.apply({ enabled: $event })"
      />

      <SettingsRow
        column
        label="Client Access Token"
        :description="setupMode ? 'Нажми «Получить токен», создай клиент Genius и вставь сюда Client Access Token. Он хранится только на этом компьютере.' : 'genius.com/api-clients → New API Client. App Name - любое, например mashiro. App Website URL и Redirect URI обязательные, подойдёт https://example.com - без них форма не сохраняется. После Save нажми Generate Access Token и вставь строку сюда. Токен хранится только на этом компьютере.'"
      >
        <input
          :class="INPUT"
          :value="genius.token"
          type="password"
          spellcheck="false"
          autocomplete="off"
          placeholder="вставь токен"
          @change="setToken"
        />
      </SettingsRow>

      <SettingsRow
        column
        :label="setupMode ? 'Подключение' : 'Проверка и ссылки'"
        :description="genius.tokenStorageError || (setupMode ? (genius.token ? 'Токен сохранён. Проверить его можно в настройках Genius.' : 'Токен можно добавить позже.') : genius.checkResult) || 'Токен ещё не проверяли.'"
      >
        <div class="flex flex-wrap gap-2">
          <button
            :class="BUTTON"
            type="button"
            v-if="!setupMode"
            :disabled="genius.checking || !genius.token.trim()"
            @click="genius.check()"
          >
            {{ genius.checking ? "Проверяем…" : "Проверить токен" }}
          </button>
          <button
            :class="BUTTON"
            type="button"
            @click="open('https://genius.com/api-clients')"
          >
            Получить токен
          </button>
          <button
            :class="BUTTON"
            type="button"
            @click="open('https://docs.genius.com/')"
          >
            Документация
          </button>
          <button v-if="!setupMode" :class="BUTTON" type="button" @click="clear">
            Очистить кеш Genius
          </button>
        </div>
      </SettingsRow>

      <SettingToggle
        :model-value="genius.showQuotes"
        label="Показывать цитаты и разборы"
        description="Комментарии сообщества Genius к отдельным строчкам."
        @update:model-value="genius.apply({ showQuotes: $event })"
      />
    </SettingsCard>
  </SettingsSection>
</template>

<script setup lang="ts">
import { Notify } from "quasar";
import { api } from "@/api/client";
import SettingToggle from "@/components/settings/SettingToggle.vue";
import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import { BUTTON, INPUT } from "@/components/settings/classes";
import { useGeniusStore } from "@/stores/genius";

defineProps<{setupMode?:boolean}>();
const genius = useGeniusStore();

function setToken(event: Event) {
  const input = event.target as HTMLInputElement;
  const value = input.value.trim();
  input.value = value;
  void genius.saveToken(value);
}

function open(url: string) {
  void api.openExternal(url);
}

async function clear() {
  await genius.clearCache();
  Notify.create({ message: "Кеш Genius очищен" });
}
</script>
