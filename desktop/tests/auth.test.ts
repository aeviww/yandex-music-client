import { beforeEach, expect, mock, test } from "bun:test";
import { reconnect } from "../src/lib/reconnect";
import { createPinia, setActivePinia } from "pinia";

const data = new Map<string, string>();
Object.defineProperty(globalThis, "localStorage", { configurable: true, value: {
  getItem: (key: string) => data.get(key) ?? null,
  removeItem: (key: string) => data.delete(key),
  setItem: (key: string, value: string) => data.set(key, value),
} });
const profile = { uid: 15 };
const api = {
  restore: mock(async () => true),
  me: mock(async () => profile),
  login: mock(async () => profile),
  logout: mock(async () => {}),
  clearDiscordPresence: mock(async () => {}),
  geniusRestore: mock(async () => "migrated"),
  geniusSave: mock(async () => {}),
};
mock.module("@/api/client", () => ({ api }));
const { useAuthStore } = await import("../src/stores/auth");
const { useGeniusStore } = await import("../src/stores/genius");

beforeEach(() => {
  setActivePinia(createPinia());
  mock.clearAllMocks();
  data.clear();
  data.set("mashiro.token", "legacy");
});

test("cold start offline keeps saved sign-in until the network returns", async () => {
  const auth = useAuthStore();
  api.me.mockRejectedValueOnce(new Error("network"));
  await auth.restore();
  expect(api.restore).toHaveBeenCalledWith("legacy");
  expect(data.has("mashiro.token")).toBe(false);
  expect(auth.reconnecting).toBe(true);
  expect(auth.isAuthenticated).toBe(true);
  expect(api.logout).not.toHaveBeenCalled();
  await auth.fetchProfile();
  expect(auth.profile?.uid).toBe(15);
  expect(auth.error).toBeNull();
});

test("locked keyring leaves the original credential intact", async () => {
  const auth = useAuthStore();
  api.restore.mockRejectedValueOnce(new Error("locked"));
  await auth.restore();
  expect(auth.storageFailed).toBe(true);
  expect(data.get("mashiro.token")).toBe("legacy");
  await auth.restore();
  expect(auth.isAuthenticated).toBe(true);
});

test("a rejected token prompts login without a retry loop", async () => {
  const auth = useAuthStore();
  api.me.mockRejectedValueOnce(new Error("AUTH_REJECTED"));
  await auth.restore();
  expect(auth.reconnecting).toBe(false);
  expect(auth.isAuthenticated).toBe(false);
  expect(api.logout).not.toHaveBeenCalled();
});

test("late network response cannot sign back in after logout", async () => {
  const auth = useAuthStore();
  await auth.restore();
  let resolve!: (p: typeof profile) => void;
  api.me.mockImplementationOnce(() => new Promise(done => { resolve = done; }));
  const request = auth.fetchProfile();
  await auth.logout();
  resolve(profile);
  await request;
  expect(auth.isAuthenticated).toBe(false);
  expect(auth.profile).toBeNull();
});

test("Genius preferences no longer contain the key after migration", async () => {
  data.set("mashiro.genius", JSON.stringify({ enabled: true, token: "old" }));
  const genius = useGeniusStore();
  await genius.restoreToken();
  expect(api.geniusRestore).toHaveBeenCalledWith("old");
  expect(genius.token).toBe("migrated");
  expect(JSON.parse(data.get("mashiro.genius")!)).not.toHaveProperty("token");
});

test("online event revalidates the saved account automatically", async () => {
  const events = new EventTarget();
  const auth = useAuthStore();
  const stop = reconnect(auth, events);
  try {
    api.me.mockRejectedValueOnce(new Error("offline"));
    await auth.restore();
    events.dispatchEvent(new Event("online"));
    await Bun.sleep(1);
    expect(auth.profile?.uid).toBe(15);
    expect(api.me).toHaveBeenCalledTimes(2);
  } finally { stop(); }
});

test("retries even if the OS never emits online, then stops", async () => {
  const auth = useAuthStore();
  const stop = reconnect(auth, new EventTarget(), 5);
  try {
    api.me.mockRejectedValueOnce(new Error("DNS not ready"));
    await auth.restore();
    await Bun.sleep(50);
    expect(auth.profile?.uid).toBe(15);
    expect(api.me).toHaveBeenCalledTimes(2);
  } finally { stop(); }
});
