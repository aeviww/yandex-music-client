import { ref, watch } from "vue";

function preference(key: string) {
  const enabled = ref(localStorage.getItem(key) === "true");
  watch(enabled, value => localStorage.setItem(key, String(value)));
  return enabled;
}

export const syncQueue = preference("syncQueue");

export const syncPins = preference("syncPins");
