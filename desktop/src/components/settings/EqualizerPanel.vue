<template>
  <div class="eq">
    <div class="toolbar">
      <button
        class="power"
        role="switch"
        aria-label="Эквалайзер"
        :aria-checked="eq.enabled"
        @click="eq.toggle()"
      >
        <Icon name="ph:power" :size="19" />{{
          eq.enabled ? "Включён" : "Выключен"
        }}
      </button>
      <InterfaceSelect
        class="presets"
        label="Пресет эквалайзера"
        :model-value="eq.activePreset"
        :options="options"
        @update:model-value="eq.usePreset($event)"
      />
      <button
        title="Сохранить свой пресет"
        aria-label="Сохранить свой пресет"
        @click="edit('save')"
      >
        <Icon name="ph:floppy-disk" :size="19" />
      </button>
      <button
        v-if="custom"
        title="Удалить пресет"
        aria-label="Удалить пресет"
        @click="edit('remove')"
      >
        <Icon name="ph:trash" :size="18" />
      </button>
      <button
        title="Сбросить частоты и предусиление"
        @click="
          eq.reset();
          action = null;
        "
      >
        <Icon name="ph:arrow-counter-clockwise" :size="17" />Сбросить
      </button>
    </div>
    <form
      v-if="action"
      @submit.prevent="confirm"
      @keydown.esc.stop="action = null"
    >
      <input
        v-if="action === 'save'"
        ref="input"
        v-model="name"
        aria-label="Название пресета"
        placeholder="Название пресета"
        maxlength="40"
        required
        @input="error = ''"
      />
      <span v-else>Удалить «{{ name }}»?</span>
      <button type="submit" class="primary">
        {{ action === "save" ? "Сохранить" : "Удалить" }}
      </button>
      <button type="button" @click="action = null">Отмена</button>
      <small v-if="error" role="alert">{{ error }}</small>
    </form>
    <EqGraph v-model="index" />
    <div class="band-list" role="group" aria-label="Полосы">
      <button
        v-for="(band, i) in eq.bands"
        :key="i"
        :class="{ muted: !band.enabled }"
        :aria-label="'Выбрать полосу ' + (i + 1)"
        :aria-pressed="index === i"
        @click="index = i"
        @contextmenu.prevent="eq.editBand(i, { enabled: !band.enabled })"
      >
        {{ i + 1 }}
      </button>
    </div>
    <div class="parameters">
      <div class="filter">
        <span>Фильтр {{ index + 1 }}</span>
        <div>
          <button
            role="switch"
            aria-label="Активная полоса"
            :aria-checked="band.enabled"
            @click="eq.editBand(index, { enabled: !band.enabled })"
          >
            <Icon name="ph:power" :size="17" />
          </button>
          <InterfaceSelect
            label="Тип фильтра"
            :options="shapes"
            :model-value="band.type"
            @update:model-value="shape"
          />
        </div>
      </div>
      <label
        v-for="field in fields"
        :key="field.key"
        :class="{ inactive: field.disabled }"
      >
        <span>{{ field.label }}</span>
        <input
          type="number"
          :aria-label="field.label"
          :min="field.min"
          :max="field.max"
          :step="field.step"
          :disabled="field.disabled"
          :value="field.disabled ? null : field.value"
          :placeholder="field.disabled ? '—' : ''"
          @change="numberChange($event, field)"
          @keydown.enter="($event.target as HTMLInputElement).blur()"
        />
        <input
          type="range"
          :aria-label="field.label"
          :disabled="field.disabled"
          :min="field.key === 'hz' ? 0 : field.min"
          :max="field.key === 'hz' ? 1 : field.max"
          :step="field.key === 'hz' ? 0.0001 : field.step"
          :value="
            field.key === 'hz' ? Math.log10(field.value / 20) / 3 : field.value
          "
          :style="{ '--fill': (field.disabled ? 0 : field.key === 'hz' ? Math.log10(field.value / 20) / 3 : (field.value - field.min) / (field.max - field.min)) * 100 + '%' }"
          :aria-valuetext="String(field.value)"
          @input="
            update(
              field.key,
              field.key === 'hz' ? 20 * 1000 ** value($event) : value($event),
            )
          "
        />
      </label>
      <button
        aria-label="Сбросить полосу"
        title="Сбросить полосу"
        @click="eq.resetBand(index)"
      >
        <Icon name="ph:arrow-counter-clockwise" :size="16" />
      </button>
    </div>
    <label class="preamp"
      >Предусиление
      <input
        type="range"
        min="-12"
        max="12"
        step=".5"
        :style="{ '--fill': (eq.preamp + 12) / 24 * 100 + '%' }"
        :value="eq.preamp"
        @input="eq.setPreamp(value($event))"
        @dblclick="eq.setPreamp(0)"
      />
      <span>{{ gain(eq.preamp) }} дБ</span>
    </label>
    <small v-if="eq.unsupported" role="alert"
      >Эквалайзер недоступен для текущего потока. Попробуй перезапустить
      трек.</small
    >
  </div>
</template>
<script setup lang="ts">
import { computed, ref, nextTick, watch } from "vue";
import EqGraph from "./EqGraph.vue";
import { types, hasGain, type Shape } from "@/lib/eqBands";
import { useEqualizerStore } from "@/stores/equalizer";
import InterfaceSelect from "@/components/layout/InterfaceSelect.vue";
const eq = useEqualizerStore();
const shapes = [...types];
const index = ref(4);
const band = computed(() => eq.bands[index.value]!);
function shape(type: Shape) {
  const old = band.value.type;
  eq.editBand(index.value, {
    type,
    q:
      type === "highpass" || type === "lowpass"
        ? 0.71
        : old === "lowpass" || old === "highpass"
          ? 1.1
          : band.value.q,
  });
}
const fields = computed(
  () =>
    [
      {
        key: "hz",
        label: "Частота, Гц",
        value: band.value.hz,
        min: 20,
        max: 20000,
        step: 1,
        disabled: false,
      },
      {
        key: "gain",
        label: "Уровень, дБ",
        value: eq.gains[index.value] ?? 0,
        min: -12,
        max: 12,
        step: 0.1,
        disabled: !hasGain(band.value.type),
      },
      {
        key: "q",
        label: "Добротность Q",
        value: band.value.q,
        min: 0.1,
        max: 18,
        step: 0.01,
        disabled: band.value.type.endsWith("shelf"),
      },
    ] as const,
);
type Field = (typeof fields.value)[number];
function update(key: Field["key"], v: number) {
  if (key === "gain") eq.editBand(index.value, {}, v);
  else eq.editBand(index.value, { [key]: v });
}
function numberChange(e: Event, field: Field) {
  const el = e.target as HTMLInputElement;
  if (Number.isFinite(el.valueAsNumber)) update(field.key, el.valueAsNumber);
  el.value = String(fields.value.find((f) => f.key === field.key)!.value);
}
const options = computed(() => {
  const items = eq.presets.map((p) => ({ label: p.label, value: p.id }));
  if (eq.activePreset === "custom")
    items.unshift({ label: "Свои настройки", value: "custom" });
  return items;
});
const custom = computed(() =>
  eq.savedPresets.find((p) => p.id === eq.activePreset),
);
const name = ref(""),
  error = ref(""),
  input = ref<HTMLInputElement>();
const action = ref<"save" | "remove" | null>(null);
watch(
  () => eq.activePreset,
  () => {
    if (action.value === "remove") action.value = null;
  },
);
function edit(mode: "save" | "remove") {
  action.value = mode;
  name.value = mode === "remove" ? (custom.value?.label ?? "") : "";
  error.value = "";
  nextTick(() => input.value?.focus());
}
function confirm() {
  if (action.value === "remove" && custom.value)
    eq.removePreset(custom.value.id);
  if (action.value === "save" && !eq.savePreset(name.value)) {
    error.value = name.value.trim()
      ? "Такое название уже есть"
      : "Введи название";
    return;
  }
  action.value = null;
}
const value = (e: Event) => (e.target as HTMLInputElement).valueAsNumber;
const gain = (v = 0) => (v > 0 ? "+" : "") + v;
</script>
<style scoped>
.eq {
  display: grid;
  gap: 12px;
  min-width: 0;
  font-size: 14px;
  container-type: inline-size;
}
.toolbar,
form,
button,
.preamp {
  display: flex;
  align-items: center;
  gap: 8px;
}
.toolbar,
form {
  flex-wrap: wrap;
}
button {
  color: var(--fg-dim);
  background: var(--surface-2);
  justify-content: center;
  min-height: 40px;
  padding: 0 12px;
  border-radius: 10px;
  font: inherit;
  cursor: pointer;
  transition:
    background 0.18s,
    color 0.18s;
}
button:hover {
  background: var(--hover);
  color: var(--fg);
}
.power[aria-checked="true"],
button.primary {
  color: var(--on-accent);
  background: var(--accent);
}
.presets,
form input {
  flex: 1;
  min-width: 145px;
}
form input {
  background: var(--surface-2);
  color: var(--fg);
  border-radius: 8px;
  padding: 10px;
  border: 1px solid var(--line);
}
form span {
  flex: 1;
  overflow-wrap: anywhere;
}
form small {
  width: 100%;
}

.band-list {
  display: grid;
  grid-template-columns: repeat(10, minmax(0, 1fr));
  gap: 5px;
}
.band-list button {
  min-height: 28px;
  padding: 0;
  border-radius: 6px;
  color: var(--fg-dim);
  font-size: 12px;
  background: var(--surface-2);
  font-weight: 650;
}
.band-list button:hover {
  background: var(--hover);
  color: var(--fg);
}
.band-list button[aria-pressed="true"] {
  color: var(--on-accent);
  background: var(--accent);
}
.band-list button.muted {
  opacity: 0.55;
  text-decoration: line-through;
}
.parameters {
  display: grid;
  grid-template-columns: minmax(166px, 1.8fr) repeat(3, minmax(0, 1fr)) auto;
  gap: 12px;
  align-items: center;
}
.parameters span {
  font-size: 12px;
  color: var(--fg-dim);
}
.filter > div {
  display: flex;
  align-items: center;
  gap: 6px;
}
.filter .interface-select {
  min-width: 0;
  flex: 1;
}
.filter button,
.parameters > button {
  padding: 0 9px;
}
.filter button[aria-checked="true"] {
  color: var(--accent);
  background: color-mix(in srgb, var(--accent) 15%, var(--surface-2));
}
.parameters label,
.filter {
  display: grid;
  gap: 6px;
  min-width: 0;
  align-self: start;
}
.parameters > button {
  margin-top: 13px;
}
.parameters input[type="number"] {
  background: var(--surface-2);
  color: var(--fg);
  font: 500 14px var(--app-font);
  font-variant-numeric: tabular-nums;
  width: 100%;
  height: 34px;
  border-radius: 8px;
  padding: 0 10px;
  border: none;
}
.parameters input[type="range"] {
  width: 100%;
  min-width: 0;
  margin: 0;
  height: 12px;
}
.eq input[type="range"] {
  appearance: none;
  background: linear-gradient(to right, var(--accent) var(--fill), var(--line) var(--fill)) center / 100% 4px no-repeat;
  height: 16px;
  cursor: pointer;
}
.eq input[type="range"]::-webkit-slider-thumb {
  appearance: none;
  border-radius: 50%;
  width: 12px;
  height: 12px;
  background: var(--accent);
}
.eq input[type="range"]:disabled {
  cursor: default;
}
.eq input[type="range"]:disabled::-webkit-slider-thumb {
  opacity: 0;
}
.inactive {
  opacity: 0.45;
}
.eq :focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}
.preamp {
  gap: 16px;
  font-size: 13px;
}
.preamp input {
  min-width: 0;
  flex: 1;
}
.preamp span {
  width: 68px;
  text-align: right;
  font-variant-numeric: tabular-nums;
}
small {
  color: var(--fg-dim);
}
@container (max-width:570px) {
  .parameters {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
  }
  .filter {
    grid-column: 1/3;
  }
  .parameters > button {
    grid-column: 3;
    grid-row: 1;
    justify-self: end;
  }
  .toolbar .presets {
    order: -1;
    flex-basis: 100%;
  }
  button {
    padding-inline: 8px;
    font-size: 12px;
  }
}
</style>
