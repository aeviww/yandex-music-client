import { ref, watch } from "vue";
import { useAuthStore } from "@/stores/auth";

export function useDislikedAlbums() {
  const key = "dislikedAlbums:" + useAuthStore().profile?.uid;
  const albums = ref<Record<string, string>>({});
  try {
    albums.value = JSON.parse(localStorage.getItem(key) || "{}");
  } catch {
    localStorage.removeItem(key);
  }
  watch(albums, value => localStorage.setItem(key, JSON.stringify(value)), { deep: true });

  function toggle(id: string, title: string) {
    if (albums.value[id]) delete albums.value[id];
    else albums.value[id] = title;
  }
  return { albums, toggle };
}
