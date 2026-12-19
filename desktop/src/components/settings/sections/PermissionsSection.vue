<template>
  <SettingsSection
    id="settings-permissions"
    title="Разрешения"
    icon="ph:shield-check"
  >
    <div class="permissions">
      <h3>Подключения к другим сервисам</h3>
      <div class="modes" role="group" aria-label="Доступ к сети">
        <button
          v-for="mode in modes"
          :key="mode.id"
          :aria-pressed="settings.mode === mode.id"
          @click="save({ mode: mode.id })"
        >
          {{ mode.label }}
        </button>
      </div>
      <p>{{ modes.find((m) => m.id === settings.mode)?.text }}</p>
      <h3>Домены</h3>
      <div class="lists">
        <button
          v-for="item in lists"
          :key="item.id"
          :aria-pressed="list === item.id"
          @click="
            list = item.id;
            error = '';
          "
        >
          {{ item.title }} <span>{{ settings[item.id].length }}</span>
        </button>
      </div>
      <p>
        {{
          list === "allowed"
            ? "В режиме «Спрашивать» эти адреса открываются без запроса."
            : "Блокировка действует во всех режимах, включая поддомены."
        }}
      </p>
      <form @submit.prevent="add">
        <input
          aria-label="Домен"
          placeholder="example.org"
          v-model="domain"
          spellcheck="false"
          required
        />
        <button type="submit">
          {{ list === "allowed" ? "Разрешить" : "Заблокировать" }}
        </button>
      </form>
      <p role="alert" v-if="error">{{ error }}</p>
      <div class="entry" v-for="host in settings[list]" :key="host">
        <Icon name="ph:globe" :size="17" /><span>{{ host }}</span>
        <button :aria-label="'Удалить ' + host" @click="remove(host)">
          <Icon name="ph:x" :size="16" />
        </button>
      </div>
      <h3>Сервисы</h3>
      <SettingsCard>
        <SettingToggle
          label="Слушать вместе"
          :model-value="settings.together"
          @update:model-value="toggleTogether"
        />
        <SettingToggle
          label="Поделиться треком"
          :model-value="settings.share"
          @update:model-value="save({ share: $event })"
        />
      </SettingsCard>
      <template v-if="analyticsAvailable">
        <h3>Аналитика</h3>
        <SettingsCard>
          <SettingToggle
            label="делиться статистикой"
            :description="analyticsMotivation"
            :model-value="settings.analyticsConsent"
            @update:model-value="setAnalytics"
          />
        </SettingsCard>
        <p v-if="settings.mode === 'isolate'">
          в режиме изоляции отправка приостановлена.
        </p>
        <p
          v-else-if="
            settings.blocked.some(
              (h) =>
                'analytics.aevi.lol' === h ||
                'analytics.aevi.lol'.endsWith('.' + h),
            )
          "
        >
          домен аналитики заблокирован.
        </p>
        <p class="whitespace-pre-line">{{ analyticsDescription }}</p>
      </template>
    </div>
  </SettingsSection>
</template>
<script setup lang="ts">
import { ref } from "vue";
import { Notify } from "quasar";
import SettingsSection from "../SettingsSection.vue";
import SettingsCard from "../SettingsCard.vue";
import SettingToggle from "../SettingToggle.vue";
import { settings, changePolicy, setAnalytics } from "@/lib/network";
import {
  analyticsAvailable,
  analyticsDescription,
  analyticsMotivation,
} from "@/lib/analytics";
import { useTogetherStore } from "@/stores/together";
const modes = [
  {
    id: "ask",
    label: "Спрашивать",
    text: "Перед первым подключением к новому домену появится запрос.",
  },
  {
    id: "isolate",
    label: "Изоляция",
    text: "Доступны только Яндекс и выбранные серверы. Список разрешений на паузе.",
  },
  {
    id: "open",
    label: "Разрешать",
    text: "Сервисы подключаются без запроса, кроме заблокированных доменов.",
  },
] as const;
const lists = [
  { id: "allowed", title: "Разрешённые" },
  { id: "blocked", title: "Заблокированные" },
] as const;
const list = ref<"allowed" | "blocked">("allowed"),
  domain = ref(""),
  error = ref("");
const together = useTogetherStore();
async function save(patch: Parameters<typeof changePolicy>[0]) {
  try {
    await changePolicy(patch);
    return true;
  } catch {
    Notify.create({ message: "Не удалось сохранить разрешения" });
    return false;
  }
}
async function toggleTogether(enabled: boolean) {
  if (!enabled && together.active) await together.leave();
  await save({ together: enabled });
}
async function add() {
  error.value = "";
  try {
    const raw = domain.value.trim();
    if (!raw || /[\\/@?#:*\s]/.test(raw)) throw Error();
    const host = new URL("https://" + raw).hostname.replace(/\.$/, "");
    if (
      !host.includes(".") ||
      host
        .split(".")
        .some(
          (part) => !/^([a-z0-9]|[a-z0-9][a-z0-9-]{0,61}[a-z0-9])$/.test(part),
        )
    )
      throw Error();
    if (settings[list.value].includes(host)) {
      error.value = "Этот домен уже в списке";
      return;
    }
    const allow = list.value === "allowed";
    if (allow && settings.blocked.some((h) => host.endsWith("." + h))) {
      error.value = "Сначала разблокируй родительский домен";
      return;
    }
    const allowed = settings.allowed.filter(
      (h) => h !== host && (allow || !h.endsWith("." + host)),
    );
    const blocked = settings.blocked.filter((h) => h !== host);
    (allow ? allowed : blocked).push(host);
    if (await save({ allowed, blocked })) domain.value = "";
  } catch {
    error.value = "Введи домен без протокола и пути, например lrclib.net";
  }
}
function remove(host: string) {
  error.value = "";
  return save({ [list.value]: settings[list.value].filter((h) => h !== host) });
}
</script>
<style scoped>
.permissions {
  max-width: 720px;
  padding-bottom: 24px;
}
h3 {
  font-size: 16px;
  line-height: 1.4;
  font-weight: 600;
  margin: 28px 0 12px;
}
h3:first-child {
  margin-top: 0;
}
p {
  font-size: 14px;
  line-height: 1.55;
  color: var(--fg-dim);
  margin: 10px 0 14px;
  max-width: 68ch;
}
button,
input {
  color: inherit;
  background: transparent;
  border: 0;
  font: inherit;
}
button {
  transition:
    color 0.18s,
    background 0.18s;
}
button:hover {
  color: var(--fg);
  background: var(--hover);
}
button:focus-visible,
input:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.modes,
.lists,
form,
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.modes {
  background: var(--surface);
  padding: 4px;
  border-radius: 12px;
  gap: 4px;
}
.modes button {
  flex: 1;
  padding: 10px;
  border-radius: 9px;
  color: var(--fg-dim);
}
.modes [aria-pressed="true"] {
  background: var(--fg);
  color: var(--bg);
  font-weight: 600;
}
.lists {
  border-bottom: 1px solid var(--line);
  gap: 18px;
}
.lists button {
  padding: 5px 0 10px;
  color: var(--fg-dim);
  border-bottom: 2px solid transparent;
}
.lists [aria-pressed="true"] {
  color: var(--fg);
  border-color: var(--accent);
}
.lists span {
  margin-left: 4px;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
input {
  flex: 1;
  min-width: 120px;
  border: 1px solid var(--line);
  padding: 11px 14px;
  border-radius: 10px;
}
form button {
  padding: 12px 16px;
  background: var(--accent);
  color: var(--on-accent);
  border-radius: 10px;
  font-weight: 600;
}
.entry {
  border-bottom: 1px solid var(--line);
  padding: 10px 0;
  gap: 12px;
}
.entry span {
  flex: 1;
  overflow-wrap: anywhere;
}
.entry button {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: 8px;
}
[role="alert"] {
  color: var(--accent);
}
</style>
