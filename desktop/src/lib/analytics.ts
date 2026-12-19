import { watch } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { networkFetch } from "./networkFetch";
import { settings, ready, wizard, analyticsIdKey } from "./network";
import { usePlayerStore } from "@/stores/player/index";

export const analyticsAvailable =
  import.meta.env.VITE_ANALYTICS_DISABLED !== "true";
export const analyticsMotivation =
  "мне очень приятно видеть, сколько людей пользуются mashiro. эти циферки мотивируют меня пилить приложение дальше :)";
export const analyticsDescription =
  'я увижу, сколько раз запускали приложение, слушали музыку, включали "мою волну" и открывали тексты песен. каждое действие учитывается один раз за запуск.\n\nна analytics.aevi.lol отправляются эти события, версия приложения и случайный id установки. я не получаю названия треков и данные аккаунта. id сохраняется между запусками. если ты отключишь статистику, приложение удалит его с устройства.';
type EventName =
  "app_opened" | "playback_started" | "wave_started" | "lyrics_opened";

export function useAnalytics() {
  if (!analyticsAvailable || !isTauri()) return;
  const player = usePlayerStore();
  // At most one event of each kind per launch. The proxy calls the random installation ID "session" for compatibility.
  const seen = new Set<EventName>();
  let blocked = false;
  let pending = Promise.resolve();
  watch(
    () => settings.analyticsConsent,
    (consent) => {
      if (!consent) {
        seen.clear();
        blocked = false;
      }
    },
    { flush: "sync" },
  );
  watch(
    () =>
      ready.value &&
      settings.done &&
      settings.analyticsConsent === true &&
      settings.mode !== "isolate" &&
      !settings.blocked.some(
        (host) =>
          host === "analytics.aevi.lol" ||
          "analytics.aevi.lol".endsWith("." + host),
      ) &&
      !wizard.value,
    (enabled, _, cleanup) => {
      if (!enabled) return;
      const controller = new AbortController();
      const { signal } = controller;
      const session =
        localStorage.getItem(analyticsIdKey) || crypto.randomUUID();
      localStorage.setItem(analyticsIdKey, session);
      function capture(event: EventName) {
        if (seen.has(event) || blocked) return;
        seen.add(event);
        pending = pending
          .then(async () => {
            if (signal.aborted || blocked) return;
            const version = await getVersion();
            if (signal.aborted) return;
            await networkFetch(
              "https://analytics.aevi.lol/events",
              "статистика запусков",
              {
                method: "POST",
                credentials: "omit",
                referrerPolicy: "no-referrer",
                signal,
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ event, session, version }),
              },
            );
          })
          .catch(() => {
            if (!signal.aborted) blocked = true;
          });
      }
      capture("app_opened");
      const stop = watch(
        () => [player.isPlaying, player.waveActive, player.showLyrics],
        ([playing, wave, lyrics]) => {
          if (playing) capture("playback_started");
          if (playing && wave) capture("wave_started");
          if (lyrics) capture("lyrics_opened");
        },
        { immediate: true },
      );
      cleanup(() => {
        controller.abort();
        stop();
      });
    },
    { immediate: true, flush: "sync" },
  );
}
