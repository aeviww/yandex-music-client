import { ref, shallowRef, watch } from "vue";
import { api } from "@/api/client";

export function useSection<T>(section: string | (() => string), id: () => string) {
  const data = shallowRef<T>();
  const error = ref(false);
  const loading = ref(false);
  const sectionName = typeof section === "function" ? section : () => section;

  watch([sectionName, id], async ([name, value], _, onCleanup) => {
    let active = true;
    onCleanup(() => { active = false; });
    data.value = undefined;
    error.value = false;
    loading.value = true;
    try {
      const result = await api.section<T>(name, value);
      if (active) data.value = result;
    } catch (cause) {
      if (!active) return;
      console.warn("Не удалось загрузить раздел", name, cause);
      error.value = true;
    } finally {
      if (active) loading.value = false;
    }
  }, { immediate: true });
  return { data, loading, error };
}
