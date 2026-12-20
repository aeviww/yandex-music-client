import { ref, shallowRef, watch } from "vue";
import { api } from "@/api/client";

export function useSection<T>(section: string, id: () => string) {
  const data = shallowRef<T>();
  const error = ref(false);
  const loading = ref(false);

  watch(id, async (value, _, onCleanup) => {
    let active = true;
    onCleanup(() => { active = false; });
    data.value = undefined;
    error.value = false;
    loading.value = true;
    try {
      const result = await api.section<T>(section, value);
      if (active) data.value = result;
    } catch (cause) {
      if (!active) return;
      console.warn("Не удалось загрузить раздел", section, cause);
      error.value = true;
    } finally {
      if (active) loading.value = false;
    }
  }, { immediate: true });
  return { data, loading, error };
}
