<template>
  <q-dialog v-model="open" persistent>
    <div
      class="flex w-[460px] max-w-[94vw] flex-col p-[22px] border border-solid border-[color:var(--line)] rounded-[var(--radius)] bg-[var(--surface)] gap-[14px]"
    >
      <div class="flex items-center gap-[12px]">
        <div
          class="cover w-[52px] h-[52px] flex-none overflow-hidden rounded-[calc(var(--radius)*0.8333)] bg-[var(--surface-2)] flex items-center justify-center [&_img]:block [&_img]:w-full [&_img]:h-full [&_img]:object-cover"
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
      </div>

      <template v-if="shareDialog.link">
        <div class="text-[color:var(--fg-dim)] text-[13px] leading-[1.5]">
          Ссылка готова. Отправь её кому угодно — откроется страница с плеером и
          скачиванием.
        </div>

        <div
          class="flex items-center gap-[8px] h-[38px] px-[12px] py-0 rounded-[calc(var(--radius)*0.8333)] bg-[var(--surface-2)] border border-solid border-[var(--line)]"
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
            class="inline-flex h-[34px] items-center justify-center px-[18px] py-0 border-0 rounded-[calc(var(--radius)*0.6667)] !bg-[var(--accent)] text-[color:#fff] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85]"
            type="button"
            @click="copyLink"
          >
            Скопировать
          </button>
          <button
            class="inline-flex h-[32px] items-center justify-center px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.6667)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
            type="button"
            @click="openLink"
          >
            Открыть
          </button>
          <button
            class="ml-auto inline-flex h-[32px] items-center justify-center px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.6667)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
            type="button"
            @click="close"
          >
            Готово
          </button>
        </div>
      </template>

      <template v-else>
        <div class="text-[color:var(--fg-dim)] text-[13px] leading-[1.5]">
          Сервер публикации. Адрес и токен обычно уже заполнены — менять их
          нужно только для своего сервера. Настройки сохранятся на этом
          устройстве.
        </div>

        <label class="flex flex-col gap-[6px]">
          <span class="text-[color:var(--fg-dim)] text-[12px]">Адрес сервера</span>
          <div
            class="flex items-center h-[38px] px-[12px] py-0 rounded-[calc(var(--radius)*0.8333)] bg-[var(--surface)] border border-solid border-[var(--line)] transition-[border-color,background] duration-[140ms] ease-[ease] focus-within:border-[color:rgba(255,255,255,0.16)] focus-within:bg-[var(--surface-2)]"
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
            class="flex items-center h-[38px] px-[12px] py-0 rounded-[calc(var(--radius)*0.8333)] bg-[var(--surface)] border border-solid border-[var(--line)] transition-[border-color,background] duration-[140ms] ease-[ease] focus-within:border-[color:rgba(255,255,255,0.16)] focus-within:bg-[var(--surface-2)]"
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

        <div
          v-if="shareDialog.error"
          class="text-[color:#f87171] text-[12px] leading-[1.5]"
        >
          {{ shareDialog.error }}
        </div>

        <div class="flex justify-end gap-[8px] mt-[2px]">
          <button
            class="inline-flex h-[32px] items-center justify-center px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.6667)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium select-none transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
            type="button"
            @click="close"
          >
            Отмена
          </button>
          <button
            class="inline-flex h-[34px] items-center justify-center px-[18px] py-0 border-0 rounded-[calc(var(--radius)*0.6667)] !bg-[var(--accent)] text-[color:#fff] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
            type="button"
            :disabled="!ready"
            @click="submit"
          >
            {{ shareDialog.busy ? "Загружаю…" : "Создать ссылку" }}
          </button>
        </div>

        <div class="text-[color:var(--fg-faint)] text-[11px] leading-[1.5]">
          Инструкция по запуску сервера лежит в
          <code class="text-[color:var(--fg-dim)]">share-server/README.md</code>.
        </div>
      </template>
    </div>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { api } from "@/api/client";
import { copyText } from "@/lib/clipboard";
import { artistNames } from "@/lib/format";
import {
  closeShareDialog,
  shareDialog,
  shareTrackToServer,
  writeShareConfig,
} from "@/lib/share";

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

const ready = computed(
  () => !shareDialog.busy && !!server.value.trim() && !!token.value.trim(),
);

function close(): void {
  closeShareDialog();
}

async function submit(): Promise<void> {
  const current = track.value;
  if (!current || !ready.value) return;

  shareDialog.busy = true;
  shareDialog.error = "";
  try {
    const link = await shareTrackToServer(current, {
      server: server.value,
      token: token.value,
    });
    writeShareConfig({ server: server.value, token: token.value });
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
