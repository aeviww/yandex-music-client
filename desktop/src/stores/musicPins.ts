import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { useAuthStore } from "@/stores/auth";
import { api } from "@/api/client";

export interface MusicPin {
  kind: "wave" | "artist";
  id: string;
  name: string;
  cover?: string | null;
  wave?: {
    station: string;
    name: string;
    seeds: string[];
    settings: ReturnType<typeof import("./player").usePlayerStore>["waveSettings"];
  };
}

export const useMusicPins = defineStore("musicPins", () => {
  const auth = useAuthStore();
  const pins = ref<MusicPin[]>([]);
  const busy = ref(false);
  const localOnly = ref(false);
  const key = () => "musicPins:" + auth.profile?.uid;
  const has = (id: string) => pins.value.some(pin => pin.id === id);

  watch(key, () => {
    busy.value = false;
    localOnly.value = false;
    try {
      pins.value = JSON.parse(localStorage.getItem(key()) || "[]");
    } catch {
      pins.value = [];
    }
  }, { immediate: true });

  async function toggle(pin: MusicPin) {
    if (busy.value || !auth.profile?.uid) return;
    const account = key();
    const add = !has(pin.id);
    pins.value = add ? [pin, ...pins.value] : pins.value.filter(item => item.id !== pin.id);
    localStorage.setItem(account, JSON.stringify(pins.value));
    busy.value = true;
    try {
      await api.setPin(pin.kind, pin.id, add);
      if (key() === account) localOnly.value = false;
    } catch {
      if (key() === account) localOnly.value = true;
    } finally {
      if (key() === account) busy.value = false;
    }
  }
  return { pins, busy, localOnly, has, toggle };
});
