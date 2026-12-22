<template>
  <SettingsSection
    id="settings-lyrics"
    title="Текст песни"
    icon="ph:closed-captioning"
  >
    <div class="space-y-4">
      <SettingsCard>
        <SettingsRow
          column
          label="Источник текста"
        >
          <LyricsProviders />
          <SettingsChoice v-if="sources.length>1"
            :model-value="ui.settings.lyricsSource"
            :options="sources"
            @update:model-value="ui.set('lyricsSource', $event)"
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard>
        <div class="px-5 pb-3 pt-4">
          <div
            class="text-[10.5px] font-semibold uppercase tracking-[0.08em] text-[color:var(--fg-faint)]"
          >
            Шрифт и строки
          </div>
        </div>

        <SettingsRow
          label="Шрифт"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsFont"
            :options="fonts"
            @update:model-value="ui.set('lyricsFont', $event)"
          />
        </SettingsRow>

        <SettingsRow
          v-if="ui.settings.lyricsFont === 'custom'"
          label="Свой шрифт"
        >
          <input
            :class="INPUT"
            type="text"
            placeholder="Например: Inter"
            :value="ui.settings.lyricsFontCustom"
            @change="onCustomFont"
          />
        </SettingsRow>

        <SettingsRow
          label="Выравнивание"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsAlign"
            :options="aligns"
            @update:model-value="ui.set('lyricsAlign', $event)"
          />
        </SettingsRow>

        <SettingsRow
          label="Активная строка"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsHighlight"
            :options="highlights"
            @update:model-value="ui.set('lyricsHighlight', $event)"
          />
        </SettingsRow>

        <KaraokeOptions class="px-5" />

        <SettingSlider
          label="Размер строк"
          :model-value="ui.settings.lyricsFontSize"
          :min="18"
          :max="72"
          :step="1"
          suffix=" px"
          @update:model-value="ui.set('lyricsFontSize', $event)"
        />

        <SettingSlider
          label="Между строками"
          :model-value="ui.settings.lyricsLineHeight"
          :min="1"
          :max="1.8"
          :step="0.02"
          suffix=""
          @update:model-value="ui.set('lyricsLineHeight', $event)"
        />

        <SettingSlider
          label="Жирность"
          :model-value="ui.settings.lyricsWeight"
          :min="400"
          :max="900"
          :step="50"
          suffix=""
          @update:model-value="ui.set('lyricsWeight', $event)"
        />

        <SettingSlider
          label="Яркость остальных строк"
          :model-value="ui.settings.lyricsInactive"
          :min="8"
          :max="70"
          :step="1"
          suffix="%"
          @update:model-value="ui.set('lyricsInactive', $event)"
        />

        <SettingSlider
          label="Размытие строк"
          :model-value="ui.settings.lyricsLineBlur"
          :min="0"
          :max="8"
          :step="0.5"
          suffix=" px"
          @update:model-value="ui.set('lyricsLineBlur', $event)"
        />
      </SettingsCard>

      <SettingsCard>
        <div class="px-5 pb-3 pt-4">
          <div
            class="text-[10.5px] font-semibold uppercase tracking-[0.08em] text-[color:var(--fg-faint)]"
          >
            Фон и эффекты
          </div>
        </div>

        <SettingsRow
          label="Фон панели"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsBackdrop"
            :options="backdrops"
            @update:model-value="ui.set('lyricsBackdrop', $event)"
          />
        </SettingsRow>

        <SettingToggle v-model="animatedArtwork" label="Анимированные обложки"
          description="На фоне появится видеообложка или клип трека. В тексте песни выбери фон «Обложка»." />

        <SettingSlider
          label="Размытие фона"
          :model-value="ui.settings.lyricsBackgroundBlur"
          :min="0"
          :max="90"
          :step="1"
          suffix=" px"
          @update:model-value="ui.set('lyricsBackgroundBlur', $event)"
        />

        <SettingSlider
          label="Яркость фона"
          :model-value="ui.settings.lyricsBackgroundOpacity"
          :min="0"
          :max="100"
          :step="1"
          suffix="%"
          @update:model-value="ui.set('lyricsBackgroundOpacity', $event)"
        />

        <SettingToggle
          :model-value="ui.settings.lyricsShowArtwork"
          label="Большая обложка"
          @update:model-value="ui.set('lyricsShowArtwork', $event)"
        />

        <SettingToggle
          :model-value="ui.settings.lyricsGlow"
          label="Свечение активной строки"
          @update:model-value="ui.set('lyricsGlow', $event)"
        />

        <SettingToggle
          :model-value="ui.settings.lyricsMotion"
          label="Анимация строк"
          @update:model-value="ui.set('lyricsMotion', $event)"
        />

        <SettingToggle
          :model-value="ui.settings.lyricsVisualizer"
          label="Визуализатор на весь экран"
          @update:model-value="ui.set('lyricsVisualizer', $event)"
        />

        <SettingToggle
          :model-value="ui.settings.lyricsShowCredits"
          label="Участники записи"
          @update:model-value="ui.set('lyricsShowCredits', $event)"
        />

        <SettingToggle
          :model-value="ui.settings.lyricsShowOrigin"
          label="Подпись «Источник»"
          @update:model-value="ui.set('lyricsShowOrigin', $event)"
        />
      </SettingsCard>

      <SettingsCard>
        <div class="px-5 pb-3 pt-4">
          <div
            class="text-[10.5px] font-semibold uppercase tracking-[0.08em] text-[color:var(--fg-faint)]"
          >
            Перевод
          </div>
        </div>

        <SettingToggle
          :model-value="ui.settings.lyricsTranslate"
          label="Переводить текст"
          @update:model-value="ui.set('lyricsTranslate', $event)"
        />

        <SettingsRow
          v-if="ui.settings.lyricsTranslate"
          label="Как показывать"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsTranslateMode"
            :options="translateModes"
            @update:model-value="ui.set('lyricsTranslateMode', $event)"
          />
        </SettingsRow>

        <SettingsRow
          v-if="ui.settings.lyricsTranslate"
          label="Язык перевода"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsTranslateTarget"
            :options="translateTargets"
            @update:model-value="ui.set('lyricsTranslateTarget', $event)"
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard>
        <div class="px-5 pb-3 pt-4">
          <div
            class="text-[10.5px] font-semibold uppercase tracking-[0.08em] text-[color:var(--fg-faint)]"
          >
            Разборы Genius
          </div>
        </div>

        <SettingToggle
          :model-value="ui.settings.lyricsAnnotations"
          label="Разборы строк"
          @update:model-value="ui.set('lyricsAnnotations', $event)"
        />

        <SettingsRow
          v-if="ui.settings.lyricsAnnotations"
          label="Как отмечать"
        >
          <SettingsChoice
            :model-value="ui.settings.lyricsAnnotationMark"
            :options="marks"
            @update:model-value="ui.set('lyricsAnnotationMark', $event)"
          />
        </SettingsRow>

        <SettingsRow
          label="Сбросить вид текста"
        >
          <button :class="BUTTON" type="button" @click="ui.resetLyrics()">
            Сбросить
          </button>
        </SettingsRow>
      </SettingsCard>
    </div>
  </SettingsSection>
</template>

<script setup lang="ts">
import { animatedArtwork } from "@/lib/motion";
import LyricsProviders from "@/components/LyricsProviders.vue";
import { lyricsSources as sources } from "@/lib/lyricsSource";
import KaraokeOptions from "@/components/player/KaraokeOptions.vue";
import SettingSlider from "@/components/settings/SettingSlider.vue";
import SettingToggle from "@/components/settings/SettingToggle.vue";
import SettingsCard from "@/components/settings/SettingsCard.vue";
import SettingsChoice from "@/components/settings/SettingsChoice.vue";
import SettingsRow from "@/components/settings/SettingsRow.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import { BUTTON, INPUT } from "@/components/settings/classes";
import type {
  LyricsAlign,
  LyricsAnnotationMark,
  LyricsBackdrop,
  LyricsFont,
  LyricsHighlight,
  LyricsTranslateMode,
} from "@/stores/ui/defaults";
import { useUiStore } from "@/stores/ui/index";

const ui = useUiStore();

const fonts: Array<{ value: LyricsFont; label: string }> = [
  { value: "sans", label: "Гротеск" },
  { value: "serif", label: "Антиква" },
  { value: "mono", label: "Моно" },
  { value: "custom", label: "Свой" },
];

function onCustomFont(event: Event) {
  ui.set("lyricsFontCustom", (event.target as HTMLInputElement).value.trim());
}

const aligns: Array<{ value: LyricsAlign; label: string }> = [
  { value: "left", label: "Слева" },
  { value: "center", label: "По центру" },
  { value: "right", label: "Справа" },
];

const highlights: Array<{ value: LyricsHighlight; label: string }> = [
  { value: "white", label: "Белая" },
  { value: "accent", label: "Акцент" },
  { value: "karaoke", label: "Караоке" },
];

const backdrops: Array<{ value: LyricsBackdrop; label: string }> = [
  { value: "cover", label: "Обложка" },
  { value: "gradient", label: "Градиент" },
  { value: "solid", label: "Без фона" },
];

const marks: Array<{ value: LyricsAnnotationMark; label: string }> = [
  { value: "underline", label: "Подчёркивание" },
  { value: "tint", label: "Заливка" },
  { value: "dot", label: "Значок" },
  { value: "off", label: "Без метки" },
];


const translateModes: Array<{ value: LyricsTranslateMode; label: string }> = [
  { value: "under", label: "Под строкой" },
  { value: "replace", label: "Вместо оригинала" },
];

const translateTargets: Array<{ value: string; label: string }> = [
  { value: "ru", label: "Русский" },
  { value: "en", label: "English" },
  { value: "uk", label: "Українська" },
];
</script>
