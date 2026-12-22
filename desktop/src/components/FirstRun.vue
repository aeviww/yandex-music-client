<template>
  <div class="first-run" @keydown.stop @keyup.stop>
    <SetupWave
      :interactive="d.step === 0 && ui.settings.animations"
      :class="{ lowered: d.step }"
    />
    <header data-tauri-drag-region>
      <strong v-if="d.step"
        ><img
          src="/icons/favicon-96x96.png"
          width="30"
          height="30"
          alt=""
        />mashiro</strong
      >
      <span v-else></span>
      <div class="h-9"><WindowControls /></div>
    </header>
    <main ref="viewport" :class="{ welcome: d.step === 0 }">
      <Transition :name="backward ? 'back' : 'next'" mode="out-in">
        <section
          :key="d.step"
          :class="{ intro: !d.step, extraStep: d.step === 7 }"
          aria-live="polite"
        >
          <div v-if="d.step !== 7" class="copy">
            <h1>
              <img v-if="!d.step" src="/icons/favicon-96x96.png" alt="" />{{
                titles[d.step]
              }}
            </h1>
            <p v-if="descriptions[d.step]">{{ descriptions[d.step] }}</p>
            <div v-if="!d.step" class="actions">
              <button class="primary start" @click="go(1)">
                Настроить <Icon name="ph:arrow-right" />
              </button>
              <button v-if="settings.done" class="quiet" @click="wizard = false">
                Вернуться в настройки
              </button>
              <button v-else class="quiet" :disabled="saving" @click="apply">
                Пропустить
              </button>
            </div>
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
              class="mode"
              :aria-pressed="d.mode === m.id"
              @click="d.mode = m.id"
            >
              <Icon :name="m.icon" :size="24" /><span
                ><b>{{ m.title }}</b
                ><small>{{ m.text }}</small></span
              >
              <span class="tick"
                ><Icon v-if="d.mode === m.id" name="ph:check" :size="16"
              /></span>
            </button>
          </div>
          <SetupDesign v-if="d.step === 3" />
          <LyricsProviders v-if="d.step === 4" :mode="d.mode" />
          <SetupBehavior v-if="d.step === 5" />
          <div v-if="d.step === 6" class="panel">
            <button
              class="line justify-between"
              role="switch"
              :aria-checked="d.analyticsConsent"
              @click="d.analyticsConsent = !d.analyticsConsent"
            >
              <b>делиться статистикой</b><span class="switch"></span>
            </button>
            <small class="whitespace-pre-line">{{ analyticsDescription }}</small>
            <small v-if="d.mode === 'isolate'"
              >в режиме изоляции отправка приостановлена.</small
            >
          </div>
          <SetupExtras v-if="d.step === 7" class="extras"/>
          <div v-if="d.step === 8" class="panel">
            <SettingToggle v-model="d.syncQueue" label="Очередь и текущий трек"
              description="Открой коллекцию на другом устройстве, чтобы продолжить с того же трека." />
            <SettingToggle v-model="d.syncPins" label="Закреплённые треки"
              description="Для обмена между устройствами Mashiro создаст приватный плейлист в Яндекс Музыке при первом закреплении." />
          </div>
          <div v-if="d.step === 9" class="panel review">
            <button @click="go(7)">Прочее<b>Изменить</b></button>
            <button @click="go(5)">Поведение<b>Изменить</b></button>
            <button @click="go(3)">Оформление<b>Изменить</b></button>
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
            <button v-if="analyticsAvailable" @click="go(6)">
              Аналитика<b>{{
                d.analyticsConsent ? "Выбрано участие" : "Отключена"
              }}</b>
            </button>
          </div>
          <p v-if="error" role="alert">{{ error }}</p>
        </section>
      </Transition>
    </main>
    <footer v-if="d.step">
      <button class="quiet" @click="go(d.step - 1)">
        <Icon name="ph:arrow-left" />
        Назад
      </button>
      <nav aria-label="Этапы настройки">
        <button
          v-for="{ label, i } in steps"
          :key="label"
          :aria-label="label"
          :aria-current="d.step === i + 1 ? 'step' : undefined"
          @click="go(i + 1)"
        >
          <span class="meter" aria-hidden="true"
            ><i v-for="n in 5" :key="n"></i
          ></span>
          <span>{{ label }}</span>
        </button>
      </nav>
      <button
        class="primary"
        :disabled="saving"
        @click="d.step === 9 ? apply() : go(d.step + 1)"
      >
        {{ d.step === 9 ? "Готово" : "Далее" }}
        <Icon :name="d.step === 9 ? 'ph:check' : 'ph:arrow-right'" />
      </button>
    </footer>
  </div>
</template>

<script setup lang="ts">
import SettingToggle from "@/components/settings/SettingToggle.vue";
import { syncPins, syncQueue } from "@/lib/syncSettings";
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

import {
  analyticsAvailable,
  analyticsMotivation,
  analyticsDescription,
} from "@/lib/analytics";
import SetupWave from "./SetupWave.vue";
import SetupExtras from "./SetupExtras.vue";
import SetupBehavior from "./SetupBehavior.vue";
import SetupDesign from "./SetupDesign.vue";
import LyricsProviders from "./LyricsProviders.vue";
import { ORIGIN_LABEL } from "@/lib/lyricsSource";
import { useUiStore } from "@/stores/ui";
const ui = useUiStore();
const d = reactive(getDraft());
const viewport = ref<HTMLElement>();
const steps = [
  "Серверы",
  "Сеть",
  "Оформление",
  "Тексты",
  "Поведение",
  "Аналитика",
  "Прочее",
  "Синхронизация",
  "Итог",
]
  .map((label, i) => ({ label, i }))
  .filter(({ i }) => i !== 5 || analyticsAvailable);
if (!analyticsAvailable && d.step === 6) d.step = 7;
const titles = [
  "mashiro",
  "Серверы",
  "Доступ к сети",
  "Оформление",
  "Тексты песен",
  "Поведение",
  "Аналитика",
  "Прочее",
  "Синхронизация",
  "Всё готово",
];
const descriptions = [
  "Давайте настроим",
  "Выбери, где слушать музыку вместе и делиться треками.",
  "Когда разрешать подключения к сторонним сервисам?",
  "",
  "Где искать тексты? Сними все отметки, чтобы отключить поиск.",
  "",
  analyticsMotivation,
  "",
  "Выбери, что сохранять в Яндекс Музыке. Изменить выбор можно в настройках поведения.",
  "",
];
const services = [
  { id: "together", title: "Слушать вместе", icon: "ph:users-three" },
  { id: "share", title: "Поделиться", icon: "ph:share-network" },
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
    icon: "ph:lock",
  },
  {
    id: "ask",
    title: "Спрашивать",
    text: "Подтверждать доступ к новым доменам",
    icon: "ph:list-checks",
  },
  {
    id: "open",
    title: "Без ограничений",
    text: "Автоматически подключаться к внешним сервисам",
    icon: "ph:globe",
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
  if (!analyticsAvailable && step === 6) step = d.step === 7 ? 5 : 7;
  if (step > 1 && !valid()) return;
  error.value = "";
  backward.value = step < d.step;
  d.step = step;
  viewport.value?.scrollTo(0, 0);
}
async function apply() {
  if (!valid() || saving.value) return;
  saving.value = true;
  try {
    await finish(d);
    syncQueue.value = d.syncQueue;
    syncPins.value = d.syncPins;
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
  animation: reveal .5s var(--ease) backwards;
}
.first-run.arrival {
  animation: reveal .56s .1s var(--ease) backwards;
}
.arrival .intro .copy > * {
  animation-delay: .22s;
}
.arrival .intro .copy p {
  animation-delay: .32s;
}
.arrival .intro .actions {
  animation-delay: .42s;
}
.arrival .ribbon:not(.lowered) {
  animation: unfold 1.1s .12s var(--ease) backwards;
}
.lowered {
  transform: translateY(29%) scaleY(0.66);
  opacity: 0.22;
}
.first-run:has(.welcome) {
  grid-template-rows: auto 1fr;
}
.welcome {
  padding-bottom: clamp(60px, 16vh, 180px);
}
header,
footer,
.line,
strong,
button,
nav,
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
  letter-spacing: -0.035em;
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
section {
  width: min(100%, 1060px);
  margin: auto;
  min-width: 0;
}
section:not(.intro) {
  display: grid;
  grid-template-columns: minmax(0, 0.92fr) minmax(0, 1.08fr);
  gap: 16px clamp(40px, 7vw, 112px);
  align-items: start;
}
section:not(.intro) > .extras { grid-column:1/-1; }
section.extraStep { align-self: flex-start; margin-block: 0; }
section:not(.intro) > .copy {
  padding-top: 10px;
}
section:not(.intro) > * {
  min-width: 0;
}
section:not(.intro) > [role="alert"] {
  grid-column: -2/-1;
}
.intro {
  text-align: center;
}
h1 {
  font-size: clamp(28px, 3.15vw, 46px);
  text-wrap: balance;
  line-height: 1.04;
  font-weight: 650;
  letter-spacing: -0.035em;
  margin: 12px 0;
}
.intro h1 {
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 0.18em;
  font-size: clamp(52px, min(9vw, 14vh), 96px);
  margin: 0 auto 24px;
  letter-spacing: -0.04em;
  font-weight: 800;
}
.intro h1 img {
  width: 0.88em;
  border-radius: 26%;
}
.intro .copy > * {
  animation: rise 0.86s var(--ease) backwards;
}
.intro .copy p {
  animation-delay: 0.1s;
}
.intro .actions {
  animation-delay: 0.2s;
}
.actions {
  display: flex;
  justify-content: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: 32px;
}
p {
  font-size: 16px;
  color: var(--soft);
  margin: 0;
  line-height: 1.5;
}
.intro p {
  max-width: min(470px, 68vw);
  text-wrap: balance;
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
  margin: 0;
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
  padding: 14px 4vw;
  border-top: 1px solid var(--edge);
  background: var(--bg);
}
nav {
  gap: clamp(2px, 0.65vw, 14px);
}
nav button {
  flex-direction: column;
  gap: 4px;
  padding: 5px;
  color: var(--soft);
  font-size: 13px;
  font-weight: 550;
}
nav button:hover,
nav [aria-current] {
  color: var(--ink);
}
.meter {
  display: flex;
  align-items: center;
  height: 18px;
  gap: 2px;
}
.meter i {
  width: 3px;
  background: currentColor;
  opacity: 0.5;
  height: 4px;
  border-radius: 2px;
  transition: height 0.32s var(--ease);
}
nav button:hover i {
  height: 8px;
}
nav [aria-current] i {
  height: 9px;
  color: var(--peach);
  opacity: 1;
}
nav [aria-current] i:nth-child(2) {
  height: 18px;
}
nav [aria-current] i:nth-child(4) {
  height: 14px;
}
nav [aria-current] i:last-child {
  height: 6px;
}
.panel {
  display: grid;
  gap: 14px;
  border: 0;
  border-bottom: 1px solid var(--edge);
  border-radius: 0;
  background: transparent;
  padding: 21px 4px;
  width: 100%;
}
.panel small {
  line-height: 1.5;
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
  grid-template-columns: 1.25fr 0.8fr 1fr;
  gap: 4px;
  border-radius: 14px;
  padding: 4px;
  background: var(--surface);
}
.options button {
  justify-content: center;
  border-radius: 11px;
  padding: 10px 2px;
  font-size: 14px;
  color: var(--soft);
}
.options button:hover {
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
  display: grid;
  grid-template-columns: 24px minmax(0, 1fr) 20px;
  gap: 16px;
  padding: 18px 20px;
  border-radius: var(--radius);
  background: var(--surface);
  text-align: left;
  box-shadow: inset 0 0 0 1px transparent;
  transition: background .2s, box-shadow .2s;
}
.mode:hover {
  background: var(--surface-2);
}
.mode b {
  font-size: 16px;
  font-weight: 600;
}
.mode[aria-pressed="true"] {
  background: color-mix(in srgb, var(--peach) 8%, var(--surface));
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--peach) 32%, transparent);
}
.mode:not([aria-pressed="true"]) > :first-child {
  color: var(--soft);
}
.mode .tick {
  width: 20px;
  height: 20px;
  transition: background .2s, border-color .2s;
}
.mode small {
  display: block;
  margin-top: 3px;
}
.mode[aria-pressed="true"] > :first-child {
  color: var(--peach);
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
  font-size: 15px;
  min-width: 0;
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
@keyframes unfold {
  from { opacity: 0; clip-path: inset(0 50%); }
  to { clip-path: inset(0); }
}
@keyframes reveal {
  from {
    opacity: 0;
    transform: scale(0.985);
  }
}
@keyframes rise {
  from {
    opacity: 0;
    transform: translateY(20px);
  }
}
@media (max-width: 1010px) {
  section:not(.intro, .extraStep) {
    grid-template-columns: minmax(0, 1fr);
    max-width: 570px;
  }
  nav button:not([aria-current]) span:last-child {
    display: none;
  }
  nav button[aria-current] span:last-child {
    position: absolute;
    transform: translateY(-19px);
    font-size: 11px;
  }
  nav {
    padding-top: 12px;
  }
  nav button {
    padding: 10px 4px;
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
    padding: 14px 4px;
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
  .intro p {
    max-width: 90%;
    font-size: 15px;
  }
  .intro .actions {
    gap: 4px;
    margin-top: 24px;
  }
  .primary.start {
    padding: 13px 17px;
    font-size: 15px;
    gap: 10px;
  }
  footer .quiet,
  footer .primary {
    padding: 10px;
    gap: 5px;
    font-size: 13px;
  }
  nav {
    gap: 0;
  }
  nav button {
    padding: 10px 3px;
  }
  nav button[aria-current] span:last-child {
    display: none;
  }
  nav {
    padding-top: 0;
  }
  .meter i:nth-child(even) {
    display: none;
  }
  .meter i:nth-child(3) {
    height: 6px;
  }
  nav [aria-current] i:nth-child(3) {
    height: 16px;
  }
  .ribbon:not(.lowered) {
    transform: translateY(22%) scaleY(0.62);
  }
  .lowered {
    opacity: 0.1;
  }
  .welcome {
    background: radial-gradient(
      ellipse at center,
      var(--bg) 20%,
      transparent 68%
    );
  }
  .options button {
    font-size: 12px;
  }
  .panel {
    padding: 12px;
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
