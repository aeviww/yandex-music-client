<template>
  <div
    v-if="ready && settings.done"
    class="contents"
    :inert="wizard || !!prompts.length || undefined"
  >
    <router-view />
  </div>
  <Transition name="setup">
    <FirstRun v-if="wizard" />
  </Transition>
  <q-dialog :model-value="!!prompts.length && !wizard" persistent>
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
        class="flex gap-2 [&_button]:cursor-pointer [&_button]:border-0 [&_button]:rounded-xl [&_button]:px-3 [&_button]:py-2"
      >
        <button
          class="bg-[var(--hover)] text-[var(--fg)]"
          @click="answer(false)"
        >
          Запретить
        </button>
        <button
          class="bg-[var(--hover)] text-[var(--fg)]"
          @click="answer(true)"
        >
          Один раз
        </button>
        <button
          class="bg-[var(--accent)] text-[var(--on-accent)]"
          @click="answer(true, true)"
        >
          Всегда для домена
        </button>
      </div>
    </div>
  </q-dialog>
</template>

<script setup lang="ts">
import FirstRun from "@/components/FirstRun.vue";
import { answer, prompts, ready, settings, wizard } from "@/lib/network";
import { useUiStore } from "@/stores/ui";
useUiStore().apply();
</script>
<style>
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
