import { syncPins, syncQueue } from "./syncSettings";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { reactive, ref } from "vue";
import {
  DEFAULT_SHARE_SERVER,
  DEFAULT_SHARE_TOKEN,
  readShareConfig,
  writeShareConfig,
} from "./share";
import { SERVER_KEY } from "@/stores/together/protocol";

export type Mode = "ask" | "isolate" | "open";
export type Service = "together" | "share";
export type Choice = "default" | "custom" | "off";
export const defaults = {
  together: "relay.aevi.lol",
  share: DEFAULT_SHARE_SERVER,
};
const key = "mashiro.network.v1";
const draftKey = key + ".draft";
const initial = {
  mode: "ask" as Mode,
  together: true,
  share: true,
  allowed: [] as string[],
  blocked: [] as string[],
  analyticsConsent: false,
  done: false,
};
function read<T>(name: string, fallback: T): T {
  try {
    return JSON.parse(localStorage.getItem(name) || "null") ?? fallback;
  } catch {
    return fallback;
  }
}
export const settings = reactive({ ...initial, ...read(key, initial) });
export const analyticsIdKey = "mashiro.analytics.installation";
if (!settings.analyticsConsent) localStorage.removeItem(analyticsIdKey);
export function setAnalytics(enabled: boolean) {
  if (!enabled) localStorage.removeItem(analyticsIdKey);
  settings.analyticsConsent = enabled;
  localStorage.setItem(key, JSON.stringify(settings));
}
export const wizard = ref(!settings.done);
export const ready = ref(false);
export const relayAddress = () =>
  localStorage.getItem(SERVER_KEY) || defaults.together;
export function address(raw: string, relay: boolean) {
  const value = raw.trim();
  const url = new URL(/^[a-z]+:\/\//i.test(value) ? value : "https://" + value);
  if (
    !value ||
    url.username ||
    url.password ||
    url.search ||
    url.hash ||
    !(
      relay ? ["https:", "http:", "ws:", "wss:"] : ["https:", "http:"]
    ).includes(url.protocol)
  )
    throw Error("Проверь адрес сервера");
  if (relay) {
    const local =
      ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname) &&
      !value.includes("://");
    url.protocol =
      local || ["http:", "ws:"].includes(url.protocol) ? "ws:" : "wss:";
    if (!url.pathname.endsWith("/ws"))
      url.pathname = url.pathname.replace(/\/+$/, "") + "/ws";
  }
  return url;
}
function current() {
  const share = readShareConfig();
  const service = (name: Service, value: string) => ({
    choice: (!settings[name]
      ? "off"
      : value === defaults[name]
        ? "default"
        : "custom") as Choice,
    value: value === defaults[name] ? "" : value,
  });
  return {
    step: 0,
    syncQueue: syncQueue.value,
    syncPins: syncPins.value,
    mode: settings.mode,
    analyticsConsent: settings.analyticsConsent,
    token: share.server === defaults.share ? "" : share.token,
    together: service("together", relayAddress()),
    share: service("share", share.server),
    allowed: [...settings.allowed],
  };
}
export type Draft = ReturnType<typeof current>;
export function getDraft() {
  return settings.done
    ? current()
    : { ...current(), ...read(draftKey, current()) };
}
export function saveDraft(d: Draft) {
  if (!settings.done) localStorage.setItem(draftKey, JSON.stringify(d));
}

type Prompt = { host: string; reason: string; ids: number[] };
export const prompts = reactive<Prompt[]>([]);
export async function answer(allow: boolean, remember = false) {
  const item = prompts.shift();
  if (!item) return;
  if (remember) {
    const list = allow ? settings.allowed : settings.blocked;
    if (!list.includes(item.host)) list.push(item.host);
    localStorage.setItem(key, JSON.stringify(settings));
  }
  await invoke("network_reply", { ids: item.ids, allow, remember });
}
export async function syncPolicy(next = settings) {
  if (!isTauri()) return;
  const servers: string[] = [];
  for (const name of ["share", "together"] as const) {
    if (!next[name]) continue;
    try {
      servers.push(
        address(
          name === "share" ? readShareConfig().server : relayAddress(),
          name === "together",
        ).hostname,
      );
    } catch {
      /* Invalid saved addresses grant no access. */
    }
  }
  prompts.splice(0);
  await invoke("configure_network", {
    policy: next.done
      ? { ...next, servers }
      : {
          ...initial,
          mode: "isolate",
          servers: [],
          share: false,
          together: false,
        },
  });
}
export async function initNetwork() {
  if (isTauri()) {
    const stop = await listen<{ host: string; reason: string; id: number }>(
      "network-request",
      ({ payload: p }) => {
        const group = prompts.find((x) => x.host === p.host);
        if (group) group.ids.push(p.id);
        else prompts.push({ host: p.host, reason: p.reason, ids: [p.id] });
      },
    );
    const expire = await listen<number>(
      "network-expired",
      ({ payload: id }) => {
        const index = prompts.findIndex((item) => item.ids.includes(id));
        if (index < 0) return;
        const item = prompts[index];
        item.ids = item.ids.filter((waiting) => waiting !== id);
        if (!item.ids.length) prompts.splice(index, 1);
      },
    );
    if (import.meta.hot)
      import.meta.hot.dispose(() => {
        stop();
        expire();
      });
    await syncPolicy();
  }
  ready.value = true;
}
export async function finish(d: Draft) {
  const wasTogether = settings.together;
  const oldRelay = relayAddress();
  for (const name of ["together", "share"] as const) {
    const s = d[name];
    if (s.choice === "off") continue;
    const raw = s.choice === "default" ? defaults[name] : s.value.trim();
    address(raw, name === "together");
    if (name === "together") localStorage.setItem(SERVER_KEY, raw);
    else
      writeShareConfig({
        server: raw,
        token:
          s.choice === "default"
            ? readShareConfig().server === defaults.share
              ? readShareConfig().token
              : DEFAULT_SHARE_TOKEN
            : d.token,
      });
  }
  const next = {
    mode: d.mode,
    analyticsConsent: d.analyticsConsent,
    allowed: d.allowed,
    blocked: settings.blocked,
    done: true,
    together: d.together.choice !== "off",
    share: d.share.choice !== "off",
  };
  await syncPolicy(next);
  localStorage.setItem(key, JSON.stringify(next));
  if (!next.analyticsConsent) localStorage.removeItem(analyticsIdKey);
  Object.assign(settings, next);
  if (
    wasTogether &&
    (!settings.together || oldRelay !== relayAddress()) &&
    isTauri()
  )
    await Promise.allSettled([
      invoke("together_leave"),
      invoke("together_relay_leave"),
    ]);
  localStorage.removeItem(draftKey);
  wizard.value = false;
}

export async function changePolicy(
  patch: Partial<
    Pick<typeof settings, "mode" | "allowed" | "blocked" | "together" | "share">
  >,
) {
  const next = { ...settings, ...patch };
  await syncPolicy(next);
  localStorage.setItem(key, JSON.stringify(next));
  Object.assign(settings, next);
}

type Feature = Service | "lyrics";
export const activation = ref<Feature>();
let pending: ((enabled: boolean) => void) | undefined;
export function askEnable(feature: Feature) {
  if (feature !== "lyrics" && settings[feature]) return Promise.resolve(true);
  if (pending) return Promise.resolve(false);
  activation.value = feature;
  return new Promise<boolean>((resolve) => {
    pending = resolve;
  });
}
export async function resolveActivation(ok: boolean) {
  const feature = activation.value;
  if (!feature) return;
  if (ok && feature !== "lyrics") {
    try {
      await changePolicy({ [feature]: true });
    } catch {
      const { Notify } = await import("quasar");
      Notify.create({
        message: "Не удалось включить функцию. Попробуй ещё раз.",
      });
      ok = false;
    }
  }
  activation.value = undefined;
  pending?.(ok);
  pending = undefined;
}
