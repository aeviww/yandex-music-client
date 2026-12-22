<template>
  <Transition name="login-exit">
  <div
    v-if="ready && (!auth.isAuthenticated || settings.done)"
    :class="!auth.isAuthenticated && !settings.done ? 'login-stage' : 'contents'"
    :inert="showWizard || !!prompts.length || undefined"
  >
    <router-view />
  </div>
  </Transition>
  <Transition name="setup">
    <FirstRun v-if="showWizard" :class="{ arrival: !settings.done }" />
  </Transition>
  <q-dialog
    :model-value="!!activation"
    @update:model-value="resolveActivation(false)"
  >
    <div
      v-if="activation"
      class="w-[420px] rounded-2xl bg-[var(--surface)] p-6 text-[var(--fg)]"
    >
      <h2 class="m-0 text-xl font-semibold">
        {{
          activation === "lyrics"
            ? "Поиск текстов выключен"
            : activation === "share"
              ? "Публикация треков выключена"
              : "Совместное прослушивание выключено"
        }}
      </h2>
      <p class="mt-3 text-[color:var(--fg-dim)]">
        {{
          activation === "lyrics"
            ? "Включить поиск текстов в Яндекс Музыке?"
            : "Включить с текущими настройками сервера?"
        }}
      </p>
      <div
        class="mt-6 flex justify-end gap-3 [&_button]:cursor-pointer [&_button]:rounded-xl [&_button]:border-0 [&_button]:px-4 [&_button]:py-2"
      >
        <button
          class="bg-transparent text-[var(--fg)]"
          @click="resolveActivation(false)"
        >
          Отмена
        </button>
        <button
          class="bg-[var(--accent)] text-[var(--on-accent)]"
          @click="resolveActivation(true)"
        >
          Включить
        </button>
      </div>
    </div>
  </q-dialog>
  <q-dialog :model-value="!!prompts.length && !showWizard" persistent>
    <div
      v-if="prompts[0]"
      class="w-[440px] rounded-2xl bg-[var(--surface)] p-6 text-[var(--fg)]"
    >
      <div class="text-sm text-[color:var(--fg-dim)]">
        {{ prompts[0].reason }}
      </div>
      <h2 class="my-4 text-xl font-bold break-words">
        Разрешить подключение к {{ prompts[0].host }}?
      </h2>
      <div
        class="flex flex-wrap gap-2 [&_button]:cursor-pointer [&_button]:border-0 [&_button]:rounded-xl [&_button]:px-3 [&_button]:py-2"
      >
        <button
          class="bg-[var(--hover)] text-[var(--fg)]"
          @click="answer(false)"
        >
          Не сейчас
        </button>
        <button
          class="bg-[var(--hover)] text-[var(--fg)]"
          @click="answer(true)"
        >
          Разрешить один раз
        </button>
        <button
          class="bg-[var(--accent)] text-[var(--on-accent)]"
          @click="answer(true, true)"
        >
          Разрешить всегда
        </button>
        <button
          class="bg-transparent text-[var(--fg-dim)]"
          @click="answer(false, true)"
        >
          Заблокировать домен
        </button>
      </div>
    </div>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useAuthStore } from "@/stores/auth";
import { useAnalytics } from "@/lib/analytics";
import FirstRun from "@/components/FirstRun.vue";
import {
  activation,
  resolveActivation,
  answer,
  prompts,
  ready,
  settings,
  wizard,
} from "@/lib/network";
import { useUiStore } from "@/stores/ui";
const auth = useAuthStore();
const showWizard = computed(
  () => ready.value && auth.isAuthenticated && wizard.value,
);
useUiStore().apply();
useAnalytics();
</script>
<style>
.login-stage {
  height: 100%;
}
.login-stage.login-exit-leave-active {
  position: fixed;
  inset: 0;
  pointer-events: none;
  transition: opacity .32s ease, transform .45s cubic-bezier(.22,.74,.18,1);
}
.login-stage.login-exit-leave-to {
  opacity: 0;
  transform: translateY(-14px) scale(.97);
}
.setup-leave-active {
  transition:
    opacity 0.36s,
    transform 0.42s cubic-bezier(0.2, 0.75, 0.2, 1);
  pointer-events: none;
}
.setup-leave-to {
  opacity: 0;
  transform: scale(1.035);
}
</style>
