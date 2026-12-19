<template>
  <q-dialog transition-show="fade" transition-hide="fade" :transition-duration="220" v-model="open" persistent>
    <div
      class="flex w-[460px] max-w-[94vw] flex-col p-[22px] border border-solid border-[color:var(--line)] rounded-[var(--radius)] bg-[var(--surface)] gap-[14px]"
    >
      <div class="flex items-center gap-[12px]">
        <div
          class="!rounded-[var(--art-radius)] w-[52px] h-[52px] flex-none overflow-hidden rounded-[var(--radius-item)] bg-[var(--surface-2)] flex items-center justify-center [&_img]:block [&_img]:w-full [&_img]:h-full [&_img]:object-cover"
        >
          <img v-if="track?.cover_url" :src="track.cover_url" alt="" />
          <Icon
            v-else
            name="mingcute:music-line"
            :size="22"
            class="text-[color:var(--fg-faint)]"
          />
        </div>
        <div class="min-w-0">
          <div
            class="text-[color:var(--fg)] text-[15px] font-semibold leading-[1.3] truncate"
          >
            {{ track?.title }}
          </div>
          <div class="text-[color:var(--fg-dim)] text-[12px] truncate">
            {{ artist }}
          </div>
        </div>
        <div
          class="ml-auto flex h-[30px] w-[30px] flex-none items-center justify-center rounded-full text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
          @click="close"
        >
          <Icon name="mingcute:close-line" :size="16" />
        </div>
      </div>

      <template v-if="shareDialog.link">
        <div class="text-[color:var(--fg-dim)] text-[13px] leading-[1.5]">
          По ссылке можно послушать и скачать трек.
        </div>

        <div
          class="flex items-center gap-[8px] h-[38px] px-[12px] py-0 rounded-[var(--radius-item)] bg-[var(--surface-2)] border border-solid border-[var(--line)]"
        >
          <input
            :value="shareDialog.link"
            readonly
            spellcheck="false"
            class="flex-1 min-w-0 bg-transparent outline-none border-0 text-[color:var(--fg)] text-[13px]"
            @focus="selectLink"
          />
        </div>

        <div class="flex items-center gap-[8px]">
          <button
            class="inline-flex h-9 items-center justify-center px-5 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85]"
            type="button"
            @click="copyLink"
          >
            Скопировать
          </button>
          <button
            class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
            type="button"
            @click="openLink"
          >
            Открыть
          </button>
          <button
            class="ml-auto inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
            type="button"
            @click="close"
          >
            Готово
          </button>
        </div>
      </template>

      <template v-else>
        <div class="text-[color:var(--fg-dim)] text-[13px] leading-[1.5]">
          Как поделиться?
        </div>

        <div class="flex flex-col gap-[8px]">
          <button
            v-for="option in options"
            :key="option.value"
            type="button"
            class="flex w-full items-start gap-[11px] rounded-[var(--radius-item)] border border-solid p-[11px] text-left select-none transition-[background,border-color] duration-[120ms] ease-[ease]"
            :class="
              shareDialog.mode === option.value
                ? 'border-[color-mix(in_srgb,var(--accent)_60%,var(--line))] bg-[color-mix(in_srgb,var(--accent)_8%,transparent)]'
                : 'border-[var(--line)] bg-[var(--surface-2)] hover:bg-[var(--hover)]'
            "
            @click="shareDialog.mode = option.value"
          >
            <Icon
              :name="option.icon"
              :size="18"
              class="mt-[1px] flex-none"
              :class="
                shareDialog.mode === option.value
                  ? 'text-[color:var(--accent)]'
                  : 'text-[color:var(--fg-faint)]'
              "
            />
            <span class="min-w-0 flex-1">
              <span class="block text-[13px] font-semibold text-[color:var(--fg)]">
                {{ option.title }}
              </span>
              <span
                class="mt-[3px] block text-[11.5px] leading-[1.45] text-[color:var(--fg-dim)]"
              >
                {{ option.description }}
              </span>
            </span>
            <span
              class="mt-[2px] flex h-[16px] w-[16px] flex-none items-center justify-center rounded-full border border-solid transition"
              :class="
                shareDialog.mode === option.value
                  ? 'border-[var(--accent)]'
                  : 'border-[var(--line)]'
              "
            >
              <span
                v-if="shareDialog.mode === option.value"
                class="h-[8px] w-[8px] rounded-full bg-[var(--accent)]"
              />
            </span>
          </button>
        </div>

        <button
          type="button"
          class="flex items-center gap-[9px] border-0 bg-transparent p-0 select-none cursor-pointer text-left"
          @click="shareDialog.remember = !shareDialog.remember"
        >
          <span
            class="flex h-[18px] w-[18px] flex-none items-center justify-center rounded-[5px] border border-solid transition"
            :class="
              shareDialog.remember
                ? 'border-[var(--accent)] bg-[var(--accent)] text-[color:#fff]'
                : 'border-[var(--line)] bg-[var(--surface-2)] text-transparent'
            "
          >
            <Icon name="mingcute:check-line" :size="13" />
          </span>
          <span class="text-[12px] text-[color:var(--fg-dim)]">
            Запомнить мой выбор
          </span>
        </button>

        <div
          v-if="shareDialog.advanced"
          class="flex flex-col gap-[10px] rounded-[var(--radius-item)] border border-solid border-[var(--line)] p-[12px]"
        >
          <label class="flex flex-col gap-[6px]">
            <span class="text-[color:var(--fg-dim)] text-[12px]">Адрес сервера</span>
            <div
              class="flex items-center h-[38px] px-[12px] py-0 rounded-[var(--radius-item)] bg-[var(--surface)] border border-solid border-[var(--line)] transition-[border-color,background] duration-[140ms] ease-[ease] focus-within:border-[color:var(--accent)] focus-within:bg-[var(--surface-2)]"
            >
              <input
                v-model="server"
                type="url"
                spellcheck="false"
                placeholder="https://share.aevi.lol"
                class="flex-1 min-w-0 bg-transparent outline-none border-0 text-[color:var(--fg)] text-[13px] placeholder:text-[color:var(--fg-faint)]"
              />
            </div>
          </label>

          <label class="flex flex-col gap-[6px]">
            <span class="text-[color:var(--fg-dim)] text-[12px]">Токен</span>
            <div
              class="flex items-center h-[38px] px-[12px] py-0 rounded-[var(--radius-item)] bg-[var(--surface)] border border-solid border-[var(--line)] transition-[border-color,background] duration-[140ms] ease-[ease] focus-within:border-[color:var(--accent)] focus-within:bg-[var(--surface-2)]"
            >
              <input
                v-model="token"
                type="password"
                spellcheck="false"
                placeholder="SHARE_TOKEN"
                class="flex-1 min-w-0 bg-transparent outline-none border-0 text-[color:var(--fg)] text-[13px] placeholder:text-[color:var(--fg-faint)]"
              />
            </div>
          </label>
        </div>

        <div
          v-if="shareDialog.error"
          class="text-[color:#f87171] text-[12px] leading-[1.5]"
        >
          {{ shareDialog.error }}
        </div>

        <div class="flex items-center gap-[8px] mt-[2px]">
          <button
            type="button"
            class="border-0 bg-transparent p-0 text-[11.5px] text-[color:var(--fg-faint)] cursor-pointer select-none transition-colors duration-[120ms] ease-[ease] hover:text-[color:var(--fg-dim)]"
            @click="shareDialog.advanced = !shareDialog.advanced"
          >
            {{ shareDialog.advanced ? "Скрыть настройки сервера" : "Настройки сервера" }}
          </button>
          <button
            class="ml-auto inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
            type="button"
            @click="close"
          >
            Отмена
          </button>
          <button
            class="inline-flex h-9 items-center justify-center px-5 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
            type="button"
            :disabled="!ready"
            @click="submit"
          >
            {{ primaryLabel }}
          </button>
        </div>
      </template>
    </div>
  </q-dialog>
</template>

<script setup lang="ts">
import { syncPolicy } from "@/lib/network";
import { computed } from "vue";
import { api } from "@/api/client";
import { copyText } from "@/lib/clipboard";
import { artistNames } from "@/lib/format";
import { trackUrl } from "@/lib/links";
import {
  closeShareDialog,
  shareDialog,
  shareTrackToServer,
  writeShareConfig,
  writeShareMode,
  type ShareMode,
} from "@/lib/share";

const options: Array<{
  value: Exclude<ShareMode, "ask">;
  title: string;
  description: string;
  icon: string;
}> = [
  {
    value: "yandex",
    title: "Ссылка из Я.Музыки",
    description: "Скопирует ссылку на трек в Яндекс Музыке.",
    icon: "mingcute:external-link-line",
  },
  {
    value: "mp3",
    title: "MP3 на сервере",
    description:
      "Загрузит файл и скопирует ссылку на страницу с плеером.",
    icon: "mingcute:upload-2-line",
  },
];

const open = computed({
  get: () => shareDialog.open,
  set: (value: boolean) => {
    if (!value) closeShareDialog();
  },
});

const track = computed(() => shareDialog.track);
const artist = computed(() =>
  track.value ? artistNames(track.value.artists) : "",
);

const server = computed({
  get: () => shareDialog.server,
  set: (value: string) => {
    shareDialog.server = value;
  },
});

const token = computed({
  get: () => shareDialog.token,
  set: (value: string) => {
    shareDialog.token = value;
  },
});

const ready = computed(() => {
  if (shareDialog.busy) return false;
  if (shareDialog.mode === "yandex") return true;
  return !!server.value.trim() && !!token.value.trim();
});

const primaryLabel = computed(() => {
  if (shareDialog.busy) return "Загружаю…";
  return shareDialog.mode === "yandex"
    ? "Скопировать ссылку"
    : "Создать ссылку";
});

function close(): void {
  closeShareDialog();
}

async function submit(): Promise<void> {
  const current = track.value;
  if (!current || !ready.value) return;

  if (shareDialog.remember) writeShareMode(shareDialog.mode);

  if (shareDialog.mode === "yandex") {
    await copyText(trackUrl(current), "Ссылка из Я.Музыки скопирована");
    close();
    return;
  }

  shareDialog.busy = true;
  shareDialog.error = "";
  try {
    const link = await shareTrackToServer(current, {
      server: server.value,
      token: token.value,
    });
    writeShareConfig({ server: server.value, token: token.value });
    await syncPolicy();
    shareDialog.link = link;
    await copyText(link, "Ссылка на MP3 скопирована");
  } catch (error) {
    shareDialog.error =
      error instanceof Error ? error.message : "Не удалось поделиться треком";
  } finally {
    shareDialog.busy = false;
  }
}

function selectLink(event: FocusEvent): void {
  (event.target as HTMLInputElement | null)?.select();
}

function copyLink(): void {
  void copyText(shareDialog.link, "Ссылка на MP3 скопирована");
}

function openLink(): void {
  if (shareDialog.link) void api.openExternal(shareDialog.link);
}
</script>
