<template>
  <div class="first-run" @keydown.stop @keyup.stop>
    <div class="aura" aria-hidden="true"></div>
    <header data-tauri-drag-region>
      <strong
        ><img
          src="/icons/favicon-96x96.png"
          width="30"
          height="30"
          alt=""
        />mashiro</strong
      >
      <div class="h-9"><WindowControls /></div>
    </header>
    <main ref="viewport" :class="{ welcome: d.step === 0 }">
      <Transition :name="backward ? 'back' : 'next'" mode="out-in">
        <section
          :key="d.step"
          :class="{ intro: !d.step, wide: d.step === 3 }"
          aria-live="polite"
        >
          <div class="copy">
            <div class="kicker">
              {{ d.step ? "Шаг 0" + d.step + " / 06" : "Первая настройка" }}
            </div>
            <h1>{{ titles[d.step] }}</h1>
            <p v-if="descriptions[d.step]">{{ descriptions[d.step] }}</p>
            <button v-if="!d.step" class="primary start" @click="go(1)">
              Настроить <Icon name="mingcute:arrow-right-line" />
            </button>
          </div>
          <div v-if="d.step === 1" class="grid gap-3">
            <div v-for="s in services" :key="s.id" class="panel">
              <div class="line">
                <Icon :name="s.icon" /><b>{{ s.title }}</b>
              </div>
              <div class="options">
                <button
                  v-for="c in choices"
                  :key="c.id"
                  :aria-pressed="d[s.id].choice === c.id"
                  @click="choose(s.id, c.id)"
                >
                  {{ c.title }}
                </button>
              </div>
              <div v-if="d[s.id].choice === 'custom'" class="grid gap-2">
                <div class="line">
                  <input
                    v-model.trim="d[s.id].value"
                    :aria-label="s.title"
                    :placeholder="
                      s.id === 'share'
                        ? 'https://share.example.org'
                        : 'relay.example.org'
                    "
                    spellcheck="false"
                  />
                  <button
                    class="quiet"
                    :disabled="checking === s.id"
                    @click="check(s.id)"
                  >
                    {{ checking === s.id ? "Проверяю…" : "Проверить" }}
                  </button>
                </div>
                <input
                  v-if="s.id === 'share'"
                  v-model.trim="d.token"
                  type="password"
                  autocomplete="off"
                  placeholder="Ключ доступа"
                  aria-label="Ключ доступа"
                />
                <small v-if="status[s.id]">{{ status[s.id] }}</small>
              </div>
              <small v-else>{{
                d[s.id].choice === "off" ? "Функция отключена" : defaults[s.id]
              }}</small>
            </div>
          </div>
          <div v-if="d.step === 2" class="grid gap-2">
            <button
              v-for="m in modes"
              :key="m.id"
              class="panel mode"
              :aria-pressed="d.mode === m.id"
              @click="d.mode = m.id"
            >
              <Icon :name="m.icon" :size="24" /><span
                ><b>{{ m.title }}</b
                ><small>{{ m.text }}</small></span
              >
              <span class="tick"
                ><Icon
                  v-if="d.mode === m.id"
                  name="mingcute:check-line"
                  :size="16"
              /></span>
            </button>
            <details v-if="d.allowed.length">
              <summary>Разрешённые домены · {{ d.allowed.length }}</summary>
              <div
                v-for="(host, i) in d.allowed"
                :key="host"
                class="line justify-between"
              >
                {{ host
                }}<button class="quiet" @click="d.allowed.splice(i, 1)">
                  Отозвать
                </button>
              </div>
            </details>
          </div>
          <SetupDesign v-if="d.step === 3" />
          <LyricsProviders v-if="d.step === 4" :mode="d.mode" />
          <div v-if="d.step === 5" class="panel">
            <button
              class="line justify-between"
              role="switch"
              :aria-checked="d.telemetry"
              @click="d.telemetry = !d.telemetry"
            >
              <b>Участвовать в аналитике</b><span class="switch"></span>
            </button>
            <small
              >Сейчас сохраняется только выбор. Данные не отправляются.</small
            >
          </div>
          <div v-if="d.step === 6" class="panel review">
            <button @click="go(3)">Интерфейс<b>Изменить</b></button>
            <button @click="go(4)">
              Тексты песен<b>{{
                ui.settings.lyricsProviders
                  .map((id) => ORIGIN_LABEL[id])
                  .join(", ") || "Отключены"
              }}</b>
            </button>
            <button v-for="s in services" :key="s.id" @click="go(1)">
              {{ s.title
              }}<b>{{
                d[s.id].choice === "off" ? "Отключено" : value(s.id)
              }}</b>
            </button>
            <button @click="go(2)">
              Сеть<b>{{ modes.find((m) => m.id === d.mode)?.title }}</b>
            </button>
            <button @click="go(5)">
              Аналитика<b>{{
                d.telemetry ? "Выбрано участие" : "Отключена"
              }}</b>
            </button>
          </div>
          <p v-if="error" role="alert">{{ error }}</p>
        </section>
      </Transition>
    </main>
    <footer>
      <button v-if="d.step" class="quiet" @click="go(d.step - 1)">
        <Icon name="mingcute:arrow-left-line" /> Назад
      </button>
      <button v-else class="quiet" @click="apply">
        {{ settings.done ? "Закрыть" : "Пропустить" }}
      </button>
      <div v-if="d.step" class="dots" aria-hidden="true">
        <i v-for="i in 6" :key="i" :class="{ active: d.step === i }"></i>
      </div>
      <button
        v-if="d.step"
        class="primary"
        :disabled="saving"
        @click="d.step === 6 ? apply() : go(d.step + 1)"
      >
        {{ d.step === 6 ? "Готово" : "Далее" }}
        <Icon
          :name="
            d.step === 6 ? 'mingcute:check-line' : 'mingcute:arrow-right-line'
          "
        />
      </button>
      <button v-else-if="settings.done" class="quiet" @click="go(2)">
        Разрешения
      </button>
      <span v-else></span>
    </footer>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import WindowControls from "./window/WindowControls.vue";
import {
  address,
  defaults,
  finish,
  getDraft,
  saveDraft,
  settings,
  wizard,
  type Service,
} from "@/lib/network";

import SetupDesign from "./SetupDesign.vue";
import LyricsProviders from "./LyricsProviders.vue";
import { ORIGIN_LABEL } from "@/lib/lyricsSource";
import { useUiStore } from "@/stores/ui";
const ui = useUiStore();
const d = reactive(getDraft());
const viewport = ref<HTMLElement>();
const titles = [
  "Настроим mashiro",
  "Серверы",
  "Доступ к сети",
  "Интерфейс",
  "Тексты песен",
  "Аналитика",
  "Всё готово",
];
const descriptions = [
  "Выбери оформление, настрой плеер и укажи, откуда брать тексты песен.",
  "Для каждой функции можно выбрать свой адрес.",
  "Правила действуют и для фоновых подключений.",
  "Изменения сохраняются сразу",
  "Выбери источники для поиска. Чтобы отключить тексты, сними все отметки.",
  "",
  "Нажми на строку, чтобы изменить выбор.",
];
const services = [
  { id: "together", title: "Слушать вместе", icon: "mingcute:user-2-line" },
  { id: "share", title: "Поделиться", icon: "mingcute:share-2-line" },
] as const;
const choices = [
  { id: "default", title: "Стандартный" },
  { id: "custom", title: "Свой" },
  { id: "off", title: "Отключить" },
] as const;
const modes = [
  {
    id: "isolate",
    title: "Изоляция",
    text: "Только Яндекс и выбранные серверы",
    icon: "mingcute:lock-line",
  },
  {
    id: "ask",
    title: "Спрашивать",
    text: "Подтверждать доступ к новым доменам",
    icon: "mingcute:list-check-line",
  },
  {
    id: "open",
    title: "Без ограничений",
    text: "Автоматически подключаться к внешним сервисам",
    icon: "mingcute:earth-2-line",
  },
] as const;
const error = ref(""),
  backward = ref(false),
  saving = ref(false),
  checking = ref("");
const status = reactive({ share: "", together: "" });
watch(d, () => saveDraft(d), { flush: "sync" });
for (const s of services)
  watch(
    () => d[s.id].value,
    () => {
      if (s.id === "share") d.token = "";
      status[s.id] = "";
      error.value = "";
    },
  );
function choose(id: Service, choice: typeof d.share.choice) {
  status[id] = "";
  d[id].choice = choice;
  error.value = "";
}
function value(id: Service) {
  return d[id].choice === "default" ? defaults[id] : d[id].value;
}
async function check(id: Service) {
  const original = value(id);
  checking.value = id;
  try {
    const url = address(original, id === "together").href;
    await invoke("check_server", { url, relay: id === "together" });
    if (value(id) === original) status[id] = "Сервер ответил";
  } catch {
    if (value(id) === original)
      status[id] = "Не удалось подключиться. Проверь адрес.";
  } finally {
    checking.value = "";
  }
}
function valid() {
  try {
    for (const { id } of services)
      if (d[id].choice === "custom") address(value(id), id === "together");
    if (d.share.choice === "custom" && !d.token)
      throw Error("Укажи ключ для публикации треков");
    return true;
  } catch (e) {
    d.step = 1;
    error.value =
      e instanceof TypeError
        ? "Проверь адрес сервера"
        : String((e as Error).message);
    return false;
  }
}
function go(step: number) {
  if (step > 1 && !valid()) return;
  error.value = "";
  backward.value = step < d.step;
  d.step = step;
  viewport.value?.scrollTo(0, 0);
}
async function apply() {
  if (!d.step && settings.done) {
    wizard.value = false;
    return;
  }
  if (!valid() || saving.value) return;
  saving.value = true;
  try {
    await finish(d);
  } catch {
    error.value = "Не удалось сохранить настройки. Попробуй ещё раз.";
  } finally {
    saving.value = false;
  }
}
</script>
<style scoped>
.first-run {
  --ink: var(--fg, #faf8f7);
  --peach: var(--accent, #ffb59e);
  --soft: color-mix(in srgb, var(--ink) 68%, var(--bg));
  --edge: color-mix(in srgb, var(--ink) 13%, transparent);
  --ease: cubic-bezier(0.2, 0.8, 0.2, 1);
  position: fixed;
  inset: 0;
  z-index: 8000;
  isolation: isolate;
  overflow: clip;
  background: var(--bg);
  color: var(--ink);
  font: 15px/1.45 var(--app-font);
  display: grid;
  grid-template-rows: auto minmax(0, 1fr) auto;
  animation: reveal 0.55s var(--ease);
}
.aura {
  position: absolute;
  inset: -20%;
  z-index: -1;
  pointer-events: none;
  background:
    radial-gradient(
      ellipse at 76% 52%,
      color-mix(in srgb, var(--peach) 28%, transparent),
      transparent 42%
    ),
    radial-gradient(
      ellipse at 20% 90%,
      color-mix(in srgb, var(--peach) 10%, transparent),
      transparent 42%
    );
  animation: drift 13s ease-in-out infinite alternate;
  transition: opacity 0.6s;
}
.first-run:not(:has(.intro)) .aura {
  opacity: 0.45;
}
header,
footer,
.line,
strong,
button,
.dots,
.mode {
  display: flex;
  align-items: center;
  gap: 12px;
}
header,
footer {
  justify-content: space-between;
}
header {
  padding: 0 0 0 4vw;
  height: 64px;
}
header > div {
  align-self: start;
}
strong {
  font-size: 21px;
  letter-spacing: -0.05em;
  gap: 9px;
}
strong img {
  border-radius: 9px;
}
main {
  display: flex;
  overflow: auto;
  padding: 22px 6vw;
}
main:has(.wide) {
  padding: 4px 4vw 8px;
  overflow: clip;
}
section.wide {
  display: flex;
  flex-direction: column;
  min-height: 0;
  height: 100%;
  width: min(100%, 1540px);
}
.wide .copy {
  display: flex;
  align-items: baseline;
  gap: 14px;
  margin-bottom: 0;
  flex-wrap: wrap;
}
.wide h1 {
  margin: 0;
  font-size: clamp(24px, 3vw, 38px);
}
.wide .kicker {
  order: 2;
  margin-left: auto;
}
.wide p {
  font-size: 13px;
}
@media (max-width: 700px) {
  .wide p {
    display: none;
  }
}
.first-run:has(.wide) footer {
  padding-block: 12px;
}
.first-run:has(.wide) .aura {
  opacity: 0.18;
}
section {
  width: min(100%, 610px);
  margin: auto;
}
.intro {
  position: relative;
  width: min(100%, 1100px);
  padding: 0 2%;
}
.copy {
  margin-bottom: 24px;
}
.intro .copy {
  width: 100%;
  text-align: center;
  margin: 0;
  position: relative;
}
.kicker {
  color: var(--soft);
  font-size: 12px;
  font-weight: 650;
  letter-spacing: 0.14em;
  text-transform: uppercase;
}
h1 {
  font-size: clamp(33px, 4vw, 52px);
  line-height: 1.04;
  font-weight: 750;
  letter-spacing: -0.05em;
  margin: 12px 0;
}
.intro h1 {
  font-size: clamp(46px, 6.6vw, 88px);
  margin: 18px auto 24px;
  text-wrap: balance;
}
p {
  font-size: 16px;
  color: var(--soft);
  margin: 0;
  line-height: 1.5;
}
.intro p {
  max-width: 500px;
  margin-inline: auto;
  font-size: clamp(16px, 1.45vw, 20px);
}
button {
  border: 0;
  background: none;
  padding: 0;
  color: inherit;
  font: inherit;
  cursor: pointer;
  text-align: left;
  transition:
    background 0.22s,
    transform 0.24s var(--ease),
    color 0.2s,
    border-color 0.25s;
}
button:active {
  transform: scale(0.98);
}
button:focus-visible,
input:focus-visible,
summary:focus-visible {
  outline: 2px solid var(--peach);
  outline-offset: 3px;
}
button:disabled {
  opacity: 0.6;
}
.primary,
.quiet {
  font-size: 15px;
  font-weight: 600;
  border-radius: 100px;
  padding: 12px 22px;
  justify-content: center;
}
.primary {
  background: var(--peach);
  color: var(--on-accent, #241510);
}
.primary:hover {
  transform: translateY(-2px);
  filter: brightness(1.06);
}
.primary.start {
  margin-inline: auto;
  margin-top: 34px;
  padding: 16px 28px;
  gap: 22px;
  font-size: 17px;
}
.quiet {
  color: var(--soft);
  padding: 10px 14px;
}
.quiet:hover,
.review button:hover {
  color: var(--ink);
  background: var(--edge);
}
footer {
  position: relative;
  padding: 16px 5vw 26px;
}
.dots {
  gap: 6px;
  position: absolute;
  left: 50%;
  transform: translateX(-50%);
}
.dots i {
  width: 7px;
  height: 7px;
  background: var(--edge);
  border-radius: 6px;
  transition:
    width 0.45s var(--ease),
    background 0.3s;
}
.dots .active {
  background: var(--peach);
  width: 30px;
}
.panel {
  display: grid;
  gap: 14px;
  border: 1px solid var(--edge);
  border-radius: 20px;
  background: color-mix(in srgb, var(--ink) 4%, transparent);
  padding: 20px 22px;
}
.panel b {
  font-size: 17px;
  font-weight: 600;
}
small,
details {
  color: var(--soft);
  font-size: 14px;
  overflow-wrap: anywhere;
}
summary {
  cursor: pointer;
  padding: 12px 0;
}
.options {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 4px;
  border-radius: 14px;
  padding: 4px;
  background: color-mix(in srgb, var(--bg) 65%, transparent);
}
.options button {
  justify-content: center;
  border-radius: 11px;
  padding: 10px 2px;
  font-size: 14px;
  color: var(--soft);
}
.options button:hover,
.mode:hover {
  background: var(--edge);
}
.options [aria-pressed="true"] {
  background: var(--peach);
  color: var(--on-accent);
  font-weight: 600;
}
input {
  width: 100%;
  min-width: 0;
  padding: 11px 14px;
  background: var(--bg);
  border: 1px solid var(--edge);
  color: var(--ink);
  border-radius: 12px;
}
.mode {
  grid-template-columns: auto 1fr auto;
  gap: 20px;
}
.mode small {
  display: block;
  margin-top: 3px;
}
.mode[aria-pressed="true"] {
  background: color-mix(in srgb, var(--peach) 11%, transparent);
  border-color: var(--peach);
}
.tick {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 1px solid var(--edge);
}
[aria-pressed="true"] .tick,
[aria-checked="true"] .switch {
  background: var(--peach);
  color: var(--on-accent);
}
.switch {
  display: block;
  width: 44px;
  border-radius: 18px;
  background: var(--edge);
  padding: 4px;
  transition: background 0.2s;
}
.switch:before {
  content: "";
  display: block;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: currentColor;
  transition: transform 0.3s var(--ease);
}
[aria-checked="true"] .switch:before {
  transform: translateX(18px);
}
.review {
  gap: 4px;
  padding: 10px;
}
.review button {
  justify-content: space-between;
  padding: 15px;
  border-radius: 12px;
}
.review b {
  overflow-wrap: anywhere;
  text-align: right;
}
[role="alert"] {
  margin-top: 12px;
  color: var(--ink);
}
.next-enter-active,
.back-enter-active {
  transition:
    opacity 0.32s,
    transform 0.4s var(--ease);
}
.next-leave-active,
.back-leave-active {
  transition:
    opacity 0.16s,
    transform 0.19s ease-in;
}
.next-enter-from,
.back-leave-to {
  transform: translateX(26px);
  opacity: 0;
}
.back-enter-from,
.next-leave-to {
  transform: translateX(-26px);
  opacity: 0;
}
@keyframes reveal {
  from {
    opacity: 0;
    transform: scale(0.985);
  }
}
@keyframes drift {
  to {
    transform: translate(-6%, 5%) scale(1.13);
  }
}
@media (max-height: 680px) {
  header {
    height: 44px;
  }
  footer {
    padding-block: 10px;
  }
  .panel {
    padding: 14px;
    gap: 10px;
  }
  main {
    padding-block: 12px;
  }
  .copy {
    margin-bottom: 16px;
  }
}
@media (max-width: 660px) {
  .intro .copy {
    width: 100%;
  }
  .intro h1 {
    font-size: 40px;
  }
  .intro {
    text-align: center;
  }
  .intro h1,
  .intro p,
  .start {
    margin-inline: auto;
  }
  .options button {
    font-size: 12px;
  }
  .panel {
    padding: 12px;
  }
  .dots {
    display: none;
  }
  .review button {
    flex-wrap: wrap;
  }
}
@media (prefers-reduced-motion: reduce) {
  .first-run,
  .first-run * {
    transition: none !important;
    animation: none !important;
  }
}
</style>
