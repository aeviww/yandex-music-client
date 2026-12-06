<template>
  <SettingsSection
    id="settings-share"
    title="Публикация треков"
    description="Ссылки на MP3 открываются на твоём сервере публикации."
    icon="mingcute:upload-2-line"
  >
    <SettingsCard>
      <SettingsRow
        label="Адрес сервера"
        description="Например https://share.example.com — без слэша на конце."
      >
        <input
          v-model="server"
          :class="INPUT"
          type="url"
          spellcheck="false"
          placeholder="https://share.aevi.lol"
          @change="save"
        />
      </SettingsRow>

      <SettingsRow
        label="Токен"
        description="Значение SHARE_TOKEN из настроек сервера."
      >
        <input
          v-model="token"
          :class="INPUT"
          type="password"
          spellcheck="false"
          placeholder="SHARE_TOKEN"
          @change="save"
        />
      </SettingsRow>

      <SettingsRow
        label="Как это работает"
        description="В меню трека выбери «Поделиться MP3» — приложение загрузит файл и скопирует ссылку."
      >
        <span class="text-[12px] text-[color:var(--fg-faint)]">
          Инструкция: share-server/README.md
        </span>
      </SettingsRow>
    </SettingsCard>
  </SettingsSection>
</template>

<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Notify } from "quasar";
import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import { INPUT } from "@/components/settings/classes";
import {
  normalizeShareServer,
  readShareConfig,
  writeShareConfig,
} from "@/lib/share";

const server = ref("");
const token = ref("");

onMounted(() => {
  const config = readShareConfig();
  server.value = config.server;
  token.value = config.token;
});

function save(): void {
  const normalized = normalizeShareServer(server.value);
  server.value = normalized;
  writeShareConfig({ server: normalized, token: token.value });
  Notify.create({ message: "Настройки публикации сохранены" });
}
</script>
