<script setup lang="ts">
import { ref } from "vue";
import { useUiStore } from "@/stores/ui";
import { fontFamily, assets, saveAsset, type Asset } from "@/lib/appearanceFiles";
import SettingsRow from "@/components/settings/SettingsRow.vue";

const emit = defineEmits<{ change: [] }>();
const ui = useUiStore();
const props = defineProps<{ asset: Asset, label: string }>();
const error = ref("");
const input = ref<HTMLInputElement>();

async function change(file?: File) {
  error.value = "";
  try {
    if (file && props.asset !== "font") await createImageBitmap(file).then(image => image.close());
    await saveAsset(props.asset, file);
    emit("change");
    if (props.asset === "font") {
      ui.set("appFontCustom", file ? fontFamily : "");
      ui.set("appFont", file ? "custom" : "onest");
    }
  } catch {
    error.value = "Выберите подходящий файл до 25 МБ";
  } finally {
    if (input.value) input.value.value = "";
  }
}
</script>

<template>
  <SettingsRow :label="label">
    <input ref="input" hidden type="file" :accept="asset === 'font' ? '.ttf,.otf,.woff,.woff2' : 'image/png,image/jpeg,image/gif,image/webp'"
      @change="input?.files?.[0] && change(input.files[0])" />
    <div class="flex items-center gap-3">
      <span v-if="error">{{ error }}</span>
      <img v-if="asset === 'background' && assets[asset]" :src="assets[asset]" class="size-8 rounded-md object-cover" alt="" />
      <span v-if="asset === 'font'" class="max-w-32 truncate">{{ assets.font }}</span>
      <button class="rounded-[var(--radius-control)] bg-[var(--hover)] px-3 py-2 text-xs font-medium"
        @click="input?.click()">{{ asset === "marker" ? (assets.marker ? "Заменить файл" : "Свой файл или GIF") : assets[asset] ? "Заменить" : "Выбрать файл" }}</button>
      <button v-if="assets[asset]" @click="change()">Сбросить</button>
    </div>
  </SettingsRow>
</template>
