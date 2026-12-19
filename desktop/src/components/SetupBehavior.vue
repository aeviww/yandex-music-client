<template>
  <div class="behavior">
    <div class="choices" role="group" aria-label="Настройки поведения">
      <button
        v-for="group in groups"
        :key="group"
        :aria-pressed="active === group"
        @click="active = group"
      >
        {{ group }}
      </button>
    </div>
    <div v-if="active === 'Фильтры'">
      <SettingToggle
        label="Обход цензуры"
        description="Если в FckCensorData есть версия без цензуры, включать её вместо обычной."
        :model-value="ui.settings.censorBypass"
        @update:model-value="ui.set('censorBypass', $event)"
      />
      <SettingToggle
        v-if="ui.settings.censorBypass"
        label='Показывать пометку "без цензуры"'
        :model-value="ui.settings.censorBadge"
        @update:model-value="ui.set('censorBadge', $event)"
      />
      <div class="field">
        <b>Нейротреки</b>
        <p>
          Как поступать с треками, которые Slopless помечает как созданные
          нейросетью?
        </p>
        <InterfaceSelect
          label="Нейротреки"
          :options="aiActions"
          :model-value="ui.settings.aiTrackAction"
          @update:model-value="ui.set('aiTrackAction', $event)"
        />
        <p v-if="ui.settings.aiTrackAction === 'dislike'">
          Дизлайк сохранится в Яндекс Музыке и повлияет на рекомендации.
        </p>
      </div>
    </div>
    <div v-else-if="active === 'Звук'">
      <SettingToggle
        label="Выравнивать громкость"
        :model-value="ui.settings.normalizeVolume"
        @update:model-value="ui.set('normalizeVolume', $event)"
      />
      <SettingToggle
        label="Играть без пауз"
        description="Подгружать следующий трек заранее. Отключает кроссфейд."
        :model-value="ui.settings.gaplessEnabled"
        @update:model-value="ui.set('gaplessEnabled', $event)"
      />
      <SettingToggle
        label="Убирать тишину в конце трека"
        :model-value="ui.settings.trimSilence"
        @update:model-value="ui.set('trimSilence', $event)"
      />
      <SettingToggle
        label="Пропускать треки с дизлайком"
        :model-value="ui.settings.autoSkipDisliked"
        @update:model-value="ui.set('autoSkipDisliked', $event)"
      />
      <div class="field">
        <b>Когда очередь закончится</b>
        <InterfaceSelect
          label="Когда очередь закончится"
          :options="queueEndOptions"
          :model-value="queueEnd"
          @update:model-value="setQueueEnd"
        />
      </div>
    </div>
    <div v-else>
      <SettingToggle
        label="Восстанавливать очередь"
        description="При запуске вернуться к треку и позиции, на которых ты остановился."
        :model-value="ui.settings.resumeLastSession"
        @update:model-value="ui.set('resumeLastSession', $event)"
      />
      <SettingToggle
        v-if="ui.settings.resumeLastSession"
        label="Сразу включать музыку"
        description="Если выключить, трек останется на паузе."
        :model-value="ui.settings.resumeAutoplay"
        @update:model-value="ui.set('resumeAutoplay', $event)"
      />
      <SettingToggle
        label="Сворачивать в трей при закрытии"
        description="Музыка продолжит играть, когда ты закроешь окно."
        :model-value="ui.settings.minimizeToTray"
        @update:model-value="ui.set('minimizeToTray', $event)"
      />
    </div>
  </div>
</template>
<script setup lang="ts">
import { ref } from "vue";
import { useUiStore } from "@/stores/ui";
import { aiActions, queueEndOptions, useQueueEnd } from "@/stores/ui/behavior";
import SettingToggle from "./settings/SettingToggle.vue";
import InterfaceSelect from "./layout/InterfaceSelect.vue";
const ui = useUiStore();
const { queueEnd, setQueueEnd } = useQueueEnd();
const groups = ["Фильтры", "Звук", "Запуск"] as const;
const active = ref<(typeof groups)[number]>("Фильтры");
</script>
<style scoped>
.behavior {
  min-height: 360px;
}
.choices {
  display: flex;
  gap: 4px;
  border-radius: 12px;
  background: var(--surface-2);
  padding: 4px;
  margin-bottom: 10px;
}
.choices button {
  cursor: pointer;
  flex: 1;
  background: transparent;
  color: var(--fg-dim);
  border-radius: 9px;
  padding: 9px 4px;
  font: inherit;
  font-weight: 550;
  transition:
    background 0.16s,
    color 0.16s;
}
.choices button:hover {
  color: var(--fg);
}
.choices [aria-pressed="true"],
.choices [aria-pressed="true"]:hover {
  background: var(--fg);
  color: var(--bg);
}
.behavior :deep(button[role="switch"]) {
  padding-inline: 4px;
  border-bottom: 1px solid var(--edge);
}
.behavior :deep(button:focus-visible) {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.field {
  display: grid;
  gap: 9px;
  padding: 16px 4px;
}
.field b {
  font-size: 14px;
  font-weight: 600;
}
.field p {
  margin: 0;
  color: var(--fg-dim);
  font-size: 13px;
  line-height: 1.55;
}
</style>
