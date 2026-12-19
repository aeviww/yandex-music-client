<template>
  <q-select
    class="interface-select"
    :class="{ compact }"
    :model-value="modelValue"
    :options="options"
    :aria-label="label"
    borderless
    dense
    emit-value
    map-options
    hide-dropdown-icon
    behavior="menu"
    :popup-content-class="
      compact ? 'interface-options compact-options' : 'interface-options'
    "
    :transition-duration="150"
    :menu-offset="[0, 5]"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <template #selected-item="{ opt }">
      <span
        v-if="opt.palette"
        class="sample"
        :style="{ background: opt.palette }"
      ></span>
      <span class="name">{{ opt.label }}</span>
    </template>
    <template #append><Icon name="ph:caret-down" :size="16" /></template>
    <template #option="{ opt, itemProps, selected }">
      <q-item v-bind="itemProps" class="interface-option">
        <span
          v-if="opt.palette"
          class="sample"
          :style="{ background: opt.palette }"
        ></span>
        <span v-if="opt.font" class="name">
          <span class="block text-[11px] text-[var(--fg-dim)]">{{
            opt.label
          }}</span>
          <span class="block text-[17px]" :style="{ fontFamily: opt.font }"
            >Моя волна · 01:23</span
          >
        </span>
        <span v-else class="name">{{ opt.label }}</span>
        <Icon v-if="selected" name="ph:check" :size="16" />
      </q-item>
    </template>
  </q-select>
</template>
<script setup lang="ts" generic="T extends string">
defineProps<{
  modelValue: T;
  options: Array<{ label: string; value: T; palette?: string; font?: string }>;
  label: string;
  compact?: boolean;
}>();
const emit = defineEmits<{ "update:modelValue": [value: T] }>();
</script>
<style scoped>
.interface-select {
  background: var(--surface-2);
  border: 1px solid var(--line);
  border-radius: 10px;

  transition: border-color 0.16s;
}
.interface-select:hover,
.interface-select.q-field--focused {
  border-color: var(--accent);
}
.interface-select :deep(.q-field__native),
.interface-select :deep(.q-field__append) {
  color: var(--fg);
  gap: 10px;
  flex-wrap: nowrap;
  letter-spacing: normal;
}
.interface-select :deep(.q-field__append) {
  color: var(--fg-dim);
  padding-left: 6px;
}
.interface-select :deep(.q-field__control) {
  padding: 0 12px;
}
.compact :deep(.q-field__control) {
  padding: 0 8px;
}
.compact {
  width: 116px;
  flex: none;
  border-radius: 7px;
}
.compact :deep(.q-field__control),
.compact :deep(.q-field__native),
.compact :deep(.q-field__append) {
  height: 28px;
  min-height: 28px;
  font-size: 12px;
}
.sample {
  width: 34px;
  height: 20px;
  border: 1px solid #ffffff38;
  border-radius: 5px;
  flex: none;
}
.name {
  flex: 1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
<style>
.q-menu.interface-options {
  z-index: 9500;
  max-height: min(300px, 46vh) !important;
  padding: 5px;
  border: 1px solid var(--line);
  background: var(--surface-2);
  color: var(--fg);
  border-radius: 12px;
  box-shadow: 0 14px 48px #0006;
  font: 14px/1.4 var(--app-font);
  scrollbar-width: thin;
}
.q-menu.compact-options {
  min-width: 146px !important;
}
.interface-options .interface-option {
  min-height: 36px;
  padding: 7px 10px;
  display: flex;
  align-items: center;
  flex-wrap: nowrap;
  gap: 10px;
  border-radius: 7px;
}
.interface-options .interface-option.q-item--active {
  color: var(--fg);
  background: color-mix(in srgb, var(--accent) 13%, transparent);
}
.interface-options .interface-option.q-item--active .q-focus-helper {
  opacity: 0 !important;
}
.interface-options .interface-option svg {
  color: var(--accent);
}
</style>
