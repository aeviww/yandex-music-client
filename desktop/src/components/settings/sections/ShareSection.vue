<template>
  <SettingsSection
    id="settings-share"
    title="Поделиться"
    description="Как отправлять треки: ссылкой или MP3-файлом."
    icon="mingcute:share-2-line"
  >
    <button v-if="!networkSettings.share" class="rounded-xl bg-[var(--surface)] text-[var(--fg)] p-4" @click="wizard=true">Отключено · Настроить подключение</button>
    <template v-else>
    <SettingsCard>
      <SettingsRow
        label="Адрес сайта"
        description="Где открываются ссылки на MP3. Без слэша на конце."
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
        label="Ключ доступа"
        description="Нужен для загрузки на сервер. Обычно уже заполнен."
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
        label="Что делать сразу"
        description="Что происходит при нажатии «Поделиться» в меню трека."
      >
        <select v-model="mode" :class="SELECT" @change="saveMode">
          <option value="ask">Спрашивать каждый раз</option>
          <option value="yandex">Копировать ссылку</option>
          <option value="mp3">Загружать MP3</option>
        </select>
      </SettingsRow>

      <SettingsRow
        label="Подсказка"
        description="В меню трека нажми «Поделиться». Выбор можно запомнить прямо в окне."
      >
        <span class="text-[12px] text-[color:var(--fg-faint)]">
          Инструкция: share-server/README.md
        </span>
      </SettingsRow>
    </SettingsCard>
    </template>
  </SettingsSection>
</template>

<script setup lang="ts">
import { wizard, settings as networkSettings, syncPolicy } from "@/lib/network";
import { onMounted, ref, watch } from "vue";
import { Notify } from "quasar";
import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import { INPUT, SELECT } from "@/components/settings/classes";
import {
  normalizeShareServer,
  readShareConfig,
  readShareMode,
  writeShareConfig,
  writeShareMode,
  type ShareMode,
} from "@/lib/share";

const server = ref("");
const token = ref("");
const mode = ref<ShareMode>("ask");

function refresh() {
  const config = readShareConfig();
  server.value = config.server;
  token.value = config.token;
  mode.value = readShareMode();
}
onMounted(refresh);
watch(wizard, open => { if (!open) refresh(); });

function save(): void {
  const normalized = normalizeShareServer(server.value);
  server.value = normalized;
  writeShareConfig({ server: normalized, token: token.value });
  void syncPolicy();
  Notify.create({ message: "Настройки публикации сохранены" });
}

function saveMode(): void {
  writeShareMode(mode.value);
  Notify.create({ message: "Способ публикации сохранён" });
}
</script>
