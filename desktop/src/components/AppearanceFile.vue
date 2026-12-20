<script setup lang="ts">
import { ref } from "vue";
import { assets, saveAsset, type Asset } from "@/lib/appearanceFiles";
import SettingsRow from "@/components/settings/SettingsRow.vue";

const props = defineProps<{ asset: Asset, label: string }>();
const error = ref("");
const input = ref<HTMLInputElement>();

async function change(file?: File) {
  error.value = "";
  try {
    if (file) await createImageBitmap(file).then(image => image.close());
    await saveAsset(props.asset, file);
  } catch {
    error.value = "Выберите подходящий файл до 25 МБ";
  } finally {
    if (input.value) input.value.value = "";
  }
}
</script>

<template>
  <SettingsRow :label="label">
    <input ref="input" hidden type="file" accept="image/png,image/jpeg,image/gif,image/webp"
      @change="input?.files?.[0] && change(input.files[0])" />
    <div class="flex items-center gap-3">
      <span v-if="error">{{ error }}</span>
      <button @click="input?.click()">Выбрать файл</button>
      <button v-if="assets[asset]" @click="change()">Сбросить</button>
    </div>
  </SettingsRow>
</template>
